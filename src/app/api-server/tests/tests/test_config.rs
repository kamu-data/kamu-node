// Copyright Kamu Data, Inc. and contributors. All rights reserved.
//
// Use of this software is governed by the Business Source License
// included in the LICENSE file.
//
// As of the Change Date specified in that file, in accordance with
// the Business Source License, use of this software will be governed
// by the Apache License, Version 2.0.

use std::collections::BTreeMap;

use chrono::TimeDelta;
use kamu_api_server::config::{
    BackgroundAgentsHousekeepingConfig,
    HousekeepingJobConfig,
    ResourceRetentionConfig,
    ResourceRetentionValue,
};
use kamu_resources::ResourceRetentionPolicy;
use kamu_resources_services::RESOURCE_RETENTION_JOB_NAME;
use pretty_assertions::assert_eq;

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[test_group::group(resourcegen)]
#[test]
fn update_config_schema() {
    let mut resources_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    resources_path.push("../../../resources");

    let schema = setty::Config::<kamu_api_server::config::ApiServerConfig>::new()
        .json_schema()
        .to_string_pretty();
    std::fs::write(resources_path.join("api-server/config-schema.json"), schema).unwrap();
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[test_group::group(resourcegen)]
#[test]
fn update_config_readme() {
    let mut resources_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    resources_path.push("../../../resources");

    let md = setty::Config::<kamu_api_server::config::ApiServerConfig>::new().markdown();
    std::fs::write(resources_path.join("api-server/config.md"), md).unwrap();
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

const KEY: &str = "backgroundAgents.housekeeping.resourceRetention";

fn job_config(batch_size: usize, interval: &str) -> HousekeepingJobConfig {
    HousekeepingJobConfig {
        batch_size,
        interval: interval.parse().unwrap(),
        ..HousekeepingJobConfig::default()
    }
}

fn validation_error(config: &HousekeepingJobConfig) -> Option<String> {
    config.into_system(KEY).err().map(|e| e.reason())
}

#[test]
fn test_housekeeping_job_config_validation() {
    let max = HousekeepingJobConfig::MAX_BATCH_SIZE;
    let cases = [
        (job_config(0, "5m"), None),
        (job_config(max, "1s"), None),
        (
            job_config(max + 1, "5m"),
            Some(format!(
                "Internal error: {KEY}.batchSize must be at most {max}"
            )),
        ),
        (
            job_config(100, "0s"),
            Some(format!(
                "Internal error: {KEY}.interval must be greater than zero"
            )),
        ),
    ];

    for (config, expected) in cases {
        assert_eq!(validation_error(&config), expected);
    }
}

#[test]
fn test_housekeeping_job_batch_size_zero_runs_batches_of_one() {
    assert_eq!(job_config(0, "5m").into_system(KEY).unwrap().batch_size, 1);
}

#[test]
fn test_housekeeping_config_is_keyed_by_the_retention_job_name() {
    let config = BackgroundAgentsHousekeepingConfig {
        resource_retention: HousekeepingJobConfig {
            enabled: false,
            batch_size: 7,
            ..HousekeepingJobConfig::default()
        },
    };

    let job = config
        .into_system()
        .unwrap()
        .job(RESOURCE_RETENTION_JOB_NAME);

    assert_eq!((job.enabled, job.batch_size), (false, 7));
}

#[test]
fn test_resource_retention_value_maps_to_a_policy() {
    let cases = [
        ("forever", Ok(ResourceRetentionPolicy::RetainForever)),
        ("immediately", Ok(ResourceRetentionPolicy::PurgeImmediately)),
        (
            "7d",
            Ok(ResourceRetentionPolicy::RetainFor(TimeDelta::days(7))),
        ),
        (
            "1000000000y",
            Ok(ResourceRetentionPolicy::RetainFor(TimeDelta::MAX)),
        ),
        (
            "bogus",
            Err(
                "Invalid retention 'bogus': expected a duration such as '7d', 'forever' or \
                 'immediately'"
                    .to_string(),
            ),
        ),
    ];

    for (value, expected) in cases {
        assert_eq!(
            value
                .parse::<ResourceRetentionValue>()
                .map(ResourceRetentionValue::into_system),
            expected,
            "{value}"
        );
    }
}

#[test]
fn test_resource_retention_of_an_invalid_type_name_is_rejected() {
    let config = ResourceRetentionConfig {
        types: BTreeMap::from([("Bad Type".to_string(), ResourceRetentionValue::Forever)]),
        ..ResourceRetentionConfig::default()
    };

    let err = config.into_system().unwrap_err();

    assert!(
        err.reason().starts_with(
            "Internal error: Invalid resource type 'Bad Type' in resources.retention.types"
        ),
        "{}",
        err.reason()
    );
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
