// Copyright Kamu Data, Inc. and contributors. All rights reserved.
//
// Use of this software is governed by the Business Source License
// included in the LICENSE file.
//
// As of the Change Date specified in that file, in accordance with
// the Business Source License, use of this software will be governed
// by the Apache License, Version 2.0.

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::path::PathBuf;

use container_runtime::{ContainerRuntimeType, NetworkNamespaceType};
use internal_error::*;
use kamu_accounts::{AccountConfig, DidSecretEncryptionConfig};
use kamu_accounts_services::PasswordPolicyConfig;
use kamu_datasets::{SecretsEncryptionConfig, VersionedFilesConfig};
use odf::dataset::IpfsGateway;
use setty::types::UrlOrPath;
use setty::types::duration_string::DurationString;
use url::Url;

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

pub const ACCOUNT_KAMU: &str = "kamu";

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct ApiServerConfig {
    /// Authentication & authorization
    #[config(default)]
    pub auth: AuthConfig,

    /// Database
    #[config(default)]
    pub database: DatabaseConfig,

    /// Secrets encryption configuration
    #[config(default)]
    pub secrets_encryption: SecretsEncryptionConfig,

    /// Ingest and transform engines
    #[config(default)]
    pub engine: EngineConfig,

    /// Protocols
    #[config(default)]
    pub protocol: ProtocolConfig,

    /// Tokio runtime
    #[config(default)]
    pub runtime: RuntimeConfig,

    /// Dataset repository
    #[config(default)]
    pub repo: RepoConfig,

    /// File upload repository
    #[config(default)]
    pub upload_repo: UploadRepoConfig,

    /// Versioned files configuration
    #[config(default)]
    pub versioned_files: VersionedFilesConfig,

    /// External URLs
    #[config(default)]
    pub url: UrlConfig,

    /// Configuration for the flow system
    #[config(default)]
    pub flow_system: FlowSystemConfig,

    /// Configuration for webhooks
    #[config(default)]
    pub webhooks: WebhooksConfig,

    /// Ingestion's sources
    #[config(default)]
    pub source: SourceConfig,

    /// Background agents configuration (outbox, flow system events, tasks,
    /// resource controllers)
    #[config(default)]
    pub background_agents: BackgroundAgentsConfig,

    /// Resources configuration
    #[config(default)]
    pub resources: ResourcesConfig,

    /// Email gateway configuration
    #[config(default = EmailConfig::dummy())]
    pub email: EmailConfig,

    /// UNSTABLE: Identity configuration
    #[config(default)]
    pub identity: kamu_signing::entities::IdentityConfig,

    /// Search configuration
    #[config(default)]
    pub search: SearchConfig,

    /// Default quotas configured by type
    #[config(default)]
    pub quota: QuotaConfig,

    /// Experimental and temporary module configuration
    #[config(default)]
    pub extra: ExtraConfig,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Extra
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct ExtraConfig {
    #[config(default)]
    pub graphql: kamu_adapter_graphql::GqlConfig,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Runtime
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct RuntimeConfig {
    pub worker_threads: Option<usize>,
    pub max_blocking_threads: Option<usize>,
    pub thread_stack_size: Option<usize>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Quota
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct QuotaConfig {
    #[config(default)]
    pub account: QuotaAccountConfig,
}

#[derive(setty::Config, setty::Default)]
pub struct QuotaAccountConfig {
    pub default_storage_limit_in_bytes: Option<u64>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Engine
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct EngineConfig {
    /// Maximum number of engine operations that can be performed concurrently
    pub max_concurrency: Option<u32>,

    /// Type of the runtime to use when running the data processing engines
    #[config(default = ContainerRuntimeType::Podman)]
    pub runtime: ContainerRuntimeType,

    /// Type of the networking namespace (relevant when running in container
    /// environments)
    #[config(default = NetworkNamespaceType::Private)]
    pub network_ns: NetworkNamespaceType,

    /// Timeout for starting an engine container
    #[config(default = kamu::EngineProvisionerLocalConfig::default().start_timeout)]
    pub start_timeout: DurationString,

    /// Timeout for waiting the engine container to stop gracefully
    #[config(default = kamu::EngineProvisionerLocalConfig::default().shutdown_timeout)]
    pub shutdown_timeout: DurationString,

    /// UNSTABLE: Default engine images
    #[config(default)]
    pub images: EngineImagesConfig,

    /// Embedded Datafusion engine configuration
    #[config(default)]
    pub datafusion_embedded: EngineConfigDatafusion,
}

#[derive(setty::Config, setty::Default)]
pub struct EngineImagesConfig {
    /// UNSTABLE: Spark engine image
    #[config(default = kamu::EngineProvisionerLocalConfig::default().spark_image)]
    pub spark: String,

    /// UNSTABLE: Flink engine image
    #[config(default = kamu::EngineProvisionerLocalConfig::default().flink_image)]
    pub flink: String,

    /// UNSTABLE: Datafusion engine image
    #[config(default = kamu::EngineProvisionerLocalConfig::default().datafusion_image)]
    pub datafusion: String,

    /// UNSTABLE: `RisingWave` engine image
    #[config(default = kamu::EngineProvisionerLocalConfig::default().risingwave_image)]
    pub risingwave: String,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct EngineConfigDatafusion {
    /// Base configuration options
    /// See: `<https://datafusion.apache.org/user-guide/configs.html>`
    #[config(default = to_map(kamu::EngineConfigDatafusionEmbeddedBase::DEFAULT_SETTINGS), combine(merge))]
    pub base: BTreeMap<String, String>,

    /// Ingest-specific overrides to the base config
    #[config(default = to_map(kamu::EngineConfigDatafusionEmbeddedIngest::DEFAULT_OVERRIDES), combine(merge))]
    pub ingest: BTreeMap<String, String>,

    /// Batch query-specific overrides to the base config
    #[config(default = to_map(kamu::EngineConfigDatafusionEmbeddedBatchQuery::DEFAULT_OVERRIDES), combine(merge))]
    pub batch_query: BTreeMap<String, String>,

    /// Compaction-specific overrides to the base config
    #[config(default = to_map(kamu::EngineConfigDatafusionEmbeddedCompaction::DEFAULT_OVERRIDES), combine(merge))]
    pub compaction: BTreeMap<String, String>,

    // TODO: Integrate this parameter better with datafusion configuration
    /// Makes arrow batches use contiguous `Binary` and `Utf8` encodings instead
    /// of more modern `BinaryView` and `Utf8View`. This is only needed for
    /// compatibility with some older libraries that don't yet support them.
    ///
    /// See: [kamu-node#277](https://github.com/kamu-data/kamu-node/issues/277)
    #[config(default = false)]
    pub use_legacy_arrow_buffer_encoding: bool,
}

fn to_map(v: &[(&str, &str)]) -> BTreeMap<String, String> {
    v.iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect()
}

impl EngineConfigDatafusion {
    // Called by `ConfigService` right after loading.
    // TODO: Consider how to incorporate this into `setty`
    pub(crate) fn merge_with_defaults(&mut self) {
        let mut default = Self::default();

        default.base.append(&mut self.base);
        default.ingest.append(&mut self.ingest);
        default.batch_query.append(&mut self.batch_query);
        default.compaction.append(&mut self.compaction);

        self.base = default.base;
        self.ingest = default.ingest;
        self.batch_query = default.batch_query;
        self.compaction = default.compaction;
    }

    pub fn into_system(
        self,
    ) -> Result<
        (
            kamu::EngineConfigDatafusionEmbeddedIngest,
            kamu::EngineConfigDatafusionEmbeddedBatchQuery,
            kamu::EngineConfigDatafusionEmbeddedCompaction,
        ),
        InternalError,
    > {
        let from_merged_with_base = |overrides: BTreeMap<String, String>| {
            kamu::EngineConfigDatafusionEmbeddedBase::new_session_config(
                self.base.clone().into_iter().chain(overrides),
            )
            .int_err()
        };

        let ingest_config = from_merged_with_base(self.ingest)?;
        let mut batch_query_config = from_merged_with_base(self.batch_query)?;
        let compaction_config = from_merged_with_base(self.compaction)?;

        batch_query_config.set_extension(std::sync::Arc::new(
            kamu::EngineConfigDatafusionEmbeddedBatchQueryExt {
                use_legacy_arrow_buffer_encoding: self.use_legacy_arrow_buffer_encoding,
            },
        ));

        Ok((
            kamu::EngineConfigDatafusionEmbeddedIngest(ingest_config),
            kamu::EngineConfigDatafusionEmbeddedBatchQuery(batch_query_config),
            kamu::EngineConfigDatafusionEmbeddedCompaction(compaction_config),
        ))
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Auth
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct AuthConfig {
    #[config(default)]
    pub jwt_secret: String,

    #[config(default)]
    pub providers: Vec<AuthProviderConfig>,

    #[config(default)]
    pub did_encryption: DidSecretEncryptionConfig,

    #[config(default)]
    pub password_policy: PasswordPolicyConfig,

    #[config(default = true)]
    pub allow_anonymous: bool,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config)]
pub enum AuthProviderConfig {
    Github(AuthProviderConfigGitHub),
    Password(AuthProviderConfigPassword),
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config)]
pub struct AuthProviderConfigGitHub {
    pub client_id: String,
    pub client_secret: String,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct AuthProviderConfigPassword {
    #[config(default)]
    pub accounts: Vec<AccountConfig>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Repo
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct RepoConfig {
    pub repo_url: Option<UrlOrPath>,

    #[config(default)]
    pub caching: RepoCachingConfig,

    pub data_blocks_page_size: Option<usize>,
}

#[derive(setty::Config, setty::Default)]
pub struct RepoCachingConfig {
    // Caches dataset handles to avoid expensive S3 bucket scans
    #[config(default)]
    pub registry_cache_enabled: bool,

    // Stores metadata blocks in a local directory to avoid many tiny S3 requests
    #[schemars(with = "Option<String>")]
    pub metadata_local_fs_cache_path: Option<PathBuf>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// UrlConfig
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct UrlConfig {
    #[config(default_str = "http://localhost:4200")]
    pub base_url_platform: UrlOrPath,

    #[config(default_str = "http://localhost:8080")]
    pub base_url_rest: UrlOrPath,

    #[config(default_str = "grpc://localhost:50050")]
    pub base_url_flightsql: UrlOrPath,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Source
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct SourceConfig {
    /// Target number of records after which we will stop consuming from the
    /// resumable source and commit data, leaving the rest for the next
    /// iteration. This ensures that one data slice doesn't become too big.
    #[config(default = kamu::ingest::SourceConfig::default().target_records_per_slice)]
    pub target_records_per_slice: u64,

    /// MQTT-specific configuration
    #[config(default)]
    pub mqtt: MqttSourceConfig,

    /// Ethereum-specific configuration
    #[config(default)]
    pub ethereum: EthereumSourceConfig,
}

impl SourceConfig {
    pub fn to_infra_cfg(&self) -> kamu::ingest::SourceConfig {
        kamu::ingest::SourceConfig {
            target_records_per_slice: self.target_records_per_slice,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct MqttSourceConfig {
    /// Time in milliseconds to wait for MQTT broker to send us some data after
    /// which we will consider that we have "caught up" and end the polling
    /// loop.
    #[config(default = kamu::ingest::MqttSourceConfig::default().broker_idle_timeout_ms)]
    pub broker_idle_timeout_ms: u64,
}

impl MqttSourceConfig {
    pub fn to_infra_cfg(&self) -> kamu::ingest::MqttSourceConfig {
        kamu::ingest::MqttSourceConfig {
            broker_idle_timeout_ms: self.broker_idle_timeout_ms,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct EthereumSourceConfig {
    /// Default RPC endpoints to use if source does not specify one explicitly.
    #[config(default, combine(merge))]
    pub rpc_endpoints: Vec<EthRpcEndpoint>,

    /// Default number of blocks to scan within one query to `eth_getLogs` RPC
    /// endpoint.
    #[config(default = kamu::ingest::EthereumSourceConfig::default().get_logs_block_stride)]
    pub get_logs_block_stride: u64,

    /// Forces iteration to stop after the specified number of blocks were
    /// scanned even if we didn't reach the target record number. This is useful
    /// to not lose a lot of scanning progress in case of an RPC error.
    #[config(default = kamu::ingest::EthereumSourceConfig::default().commit_after_blocks_scanned)]
    pub commit_after_blocks_scanned: u64,

    /// Many providers don't yet return `blockTimestamp` from `eth_getLogs` RPC
    /// endpoint and in such cases `block_timestamp` column will be `null`.
    /// If you enable this fallback the library will perform additional call to
    /// `eth_getBlock` to populate the timestam, but this may result in
    /// significant performance penalty when fetching many log records.
    ///
    /// See: [ethereum/execution-apis#295](https://github.com/ethereum/execution-apis/issues/295)
    #[config(default = kamu::ingest::EthereumSourceConfig::default().use_block_timestamp_fallback)]
    pub use_block_timestamp_fallback: bool,
}

impl EthereumSourceConfig {
    pub fn to_infra_cfg(&self) -> kamu::ingest::EthereumSourceConfig {
        kamu::ingest::EthereumSourceConfig {
            rpc_endpoints: self
                .rpc_endpoints
                .iter()
                .map(EthRpcEndpoint::to_infra_cfg)
                .collect(),
            get_logs_block_stride: self.get_logs_block_stride,
            commit_after_blocks_scanned: self.commit_after_blocks_scanned,
            use_block_timestamp_fallback: self.use_block_timestamp_fallback,
        }
    }
}

#[derive(setty::Config)]
pub struct EthRpcEndpoint {
    pub chain_id: u64,
    pub chain_name: String,
    pub node_url: Url,
}

impl EthRpcEndpoint {
    pub fn to_infra_cfg(&self) -> kamu::ingest::EthRpcEndpoint {
        kamu::ingest::EthRpcEndpoint {
            chain_id: self.chain_id,
            chain_name: self.chain_name.clone(),
            node_url: self.node_url.clone(),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Protocol
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct ProtocolConfig {
    /// IPFS configuration
    #[config(default)]
    pub ipfs: IpfsConfig,

    /// `FlightSQL` configuration
    #[config(default)]
    pub flight_sql: FlightSqlConfig,

    /// Smart transfer protocol configuration
    #[config(default)]
    pub smart_transfer_protocol: SmartTransferProtocolConfig,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct IpfsConfig {
    /// HTTP Gateway URL to use for downloads.
    /// For safety, it defaults to `http://localhost:8080` - a local IPFS daemon.
    /// If you don't have IPFS installed, you can set this URL to
    /// one of the public gateways like `https://ipfs.io`.
    /// List of public gateways can be found here: `https://ipfs.github.io/public-gateway-checker/`
    #[config(default = IpfsGateway::default().url)]
    pub http_gateway: Url,

    /// Whether kamu should pre-resolve IPNS `DNSLink` names using DNS or leave
    /// it to the Gateway.
    #[config(default = IpfsGateway::default().pre_resolve_dnslink)]
    pub pre_resolve_dnslink: bool,
}

impl IpfsConfig {
    pub fn into_gateway_config(self) -> IpfsGateway {
        IpfsGateway {
            url: self.http_gateway,
            pre_resolve_dnslink: self.pre_resolve_dnslink,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct FlightSqlConfig {
    /// Whether clients can authenticate as 'anonymous' user
    #[config(default = true)]
    pub allow_anonymous: bool,

    /// Time after which `FlightSQL` client session will be forgotten and client
    /// will have to re-authroize (for authenticated clients)
    #[config(default_str = "30m")]
    pub authed_session_expiration_timeout: DurationString,

    /// Time after which `FlightSQL` session context will be released to free
    /// the resources (for authenticated clients)
    #[config(default_str = "5s")]
    pub authed_session_inactivity_timeout: DurationString,

    /// Time after which `FlightSQL` client session will be forgotten and client
    /// will have to re-authroize (for anonymous clients)
    #[config(default_str = "5m")]
    pub anon_session_expiration_timeout: DurationString,

    /// Time after which `FlightSQL` session context will be released to free
    /// the resources (for anonymous clients)
    #[config(default_str = "5s")]
    pub anon_session_inactivity_timeout: DurationString,
}

impl FlightSqlConfig {
    pub fn to_session_auth_config(&self) -> kamu_adapter_flight_sql::SessionAuthConfig {
        kamu_adapter_flight_sql::SessionAuthConfig {
            allow_anonymous: self.allow_anonymous,
        }
    }
    pub fn to_session_caching_config(&self) -> kamu_adapter_flight_sql::SessionCachingConfig {
        kamu_adapter_flight_sql::SessionCachingConfig {
            authed_session_expiration_timeout: self.authed_session_expiration_timeout.into(),
            authed_session_inactivity_timeout: self.authed_session_inactivity_timeout.into(),
            anon_session_expiration_timeout: self.anon_session_expiration_timeout.into(),
            anon_session_inactivity_timeout: self.anon_session_inactivity_timeout.into(),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct SmartTransferProtocolConfig {
    /// How often the server asks a pushing client for upload progress. Keep it
    /// below the idle timeout of load balancers in front of the server, or
    /// they close the connection during long uploads
    #[config(default_str = "10s")]
    pub upload_progress_interval: DurationString,
}

impl SmartTransferProtocolConfig {
    pub fn to_server_config(
        &self,
    ) -> Result<kamu_adapter_http::smart_protocol::SmartTransferProtocolServerConfig, InternalError>
    {
        let upload_progress_interval: std::time::Duration = self.upload_progress_interval.into();
        if upload_progress_interval.is_zero() {
            return InternalError::bail(
                "protocol.smartTransferProtocol.uploadProgressInterval must be greater than zero",
            );
        }
        Ok(
            kamu_adapter_http::smart_protocol::SmartTransferProtocolServerConfig {
                upload_progress_interval,
            },
        )
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Database
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
#[serde(tag = "provider")]
pub enum DatabaseConfig {
    #[default]
    InMemory,
    Sqlite(SqliteDatabaseConfig),
    Postgres(RemoteDatabaseConfig),
}

impl DatabaseConfig {
    pub fn needs_database(&self) -> bool {
        !matches!(self, DatabaseConfig::InMemory)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config)]
pub struct SqliteDatabaseConfig {
    pub database_path: String,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config)]
pub struct RemoteDatabaseConfig {
    pub credentials_policy: DatabaseCredentialsPolicyConfig,
    pub database_name: String,
    pub host: String,
    pub port: Option<u16>,
    #[config(default = database_common::DatabaseConnectionSettings::DEFAULT_MAX_CONNECTIONS)]
    pub max_connections: u32,
    pub max_lifetime_secs: Option<u64>,
    pub acquire_timeout_secs: Option<u64>,
}

#[derive(setty::Config)]
pub struct DatabaseCredentialsPolicyConfig {
    pub source: DatabaseCredentialSourceConfig,
    pub rotation_frequency_in_minutes: Option<u64>,
}

#[derive(setty::Config)]
pub enum DatabaseCredentialSourceConfig {
    RawPassword(RawDatabasePasswordPolicyConfig),
    AwsSecret(AwsSecretDatabasePasswordPolicyConfig),
}

#[derive(setty::Config)]
pub struct RawDatabasePasswordPolicyConfig {
    pub user_name: String,
    pub raw_password: String,
}

#[derive(setty::Config)]
pub struct AwsSecretDatabasePasswordPolicyConfig {
    pub secret_name: String,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Upload repo
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct UploadRepoConfig {
    #[config(default = 50)]
    pub max_file_size_mb: usize,

    #[config(default = UploadRepoStorageConfig::Local)]
    pub storage: UploadRepoStorageConfig,
}

#[derive(setty::Config)]
pub enum UploadRepoStorageConfig {
    S3(UploadRepoStorageConfigS3),
    Local,
}

#[derive(setty::Config)]
pub struct UploadRepoStorageConfigS3 {
    pub bucket_s3_url: String,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

// Defaults suit the server on Postgres, where agents are woken up by
// LISTEN/NOTIFY, so the listening timeout is only a rarely needed fallback.
// `SQLite` typically wants ~2s timeouts, ~20 batches, 1 outbox consumer
#[derive(setty::Config, setty::Default)]
pub struct ResourcesConfig {
    /// How long deleted resources are kept before they may be purged
    #[config(default)]
    pub retention: ResourceRetentionConfig,
}

/// A type's retention is, first found: its entry in `types`, the type's own
/// default, `default`. Each value is a duration such as `7d`, `forever` or
/// `immediately`
#[derive(setty::Config, setty::Default)]
pub struct ResourceRetentionConfig {
    /// Retention of the types that neither are listed in `types` nor declare
    /// their own
    #[config(default_str = "7d", combine(replace))]
    pub default: ResourceRetentionValue,

    /// Retention per resource type, by short type name such as `VariableSet`
    #[config(default)]
    pub types: BTreeMap<String, ResourceRetentionValue>,
}

impl ResourceRetentionConfig {
    pub fn into_system(&self) -> Result<kamu_resources::ResourceRetentionConfig, InternalError> {
        let types = self
            .types
            .iter()
            .map(|(type_name, value)| {
                let type_name = type_name
                    .parse::<kamu_resources::TypeName>()
                    .map_err(|err| {
                        InternalError::new(format!(
                            "Invalid resource type '{type_name}' in resources.retention.types: \
                             {err}"
                        ))
                    })?;
                Ok((type_name, value.into_system()))
            })
            .collect::<Result<_, InternalError>>()?;

        Ok(kamu_resources::ResourceRetentionConfig {
            default: self.default.into_system(),
            types,
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

/// A retention period: a duration, `forever` or `immediately`
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResourceRetentionValue {
    Immediately,
    For(DurationString),
    Forever,
}

impl ResourceRetentionValue {
    const FOREVER: &str = "forever";
    const IMMEDIATELY: &str = "immediately";

    pub fn into_system(self) -> kamu_resources::ResourceRetentionPolicy {
        use kamu_resources::ResourceRetentionPolicy as P;

        match self {
            Self::Immediately => P::PurgeImmediately,
            Self::For(duration) => P::RetainFor(
                chrono::TimeDelta::from_std(duration.into()).unwrap_or(chrono::TimeDelta::MAX),
            ),
            Self::Forever => P::RetainForever,
        }
    }
}

impl std::str::FromStr for ResourceRetentionValue {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            Self::FOREVER => Ok(Self::Forever),
            Self::IMMEDIATELY => Ok(Self::Immediately),
            duration => duration.parse().map(Self::For).map_err(|_| {
                format!(
                    "Invalid retention '{duration}': expected a duration such as '7d', '{}' or \
                     '{}'",
                    Self::FOREVER,
                    Self::IMMEDIATELY
                )
            }),
        }
    }
}

impl std::fmt::Display for ResourceRetentionValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Immediately => f.write_str(Self::IMMEDIATELY),
            Self::For(duration) => duration.fmt(f),
            Self::Forever => f.write_str(Self::FOREVER),
        }
    }
}

impl std::fmt::Debug for ResourceRetentionValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

impl serde::Serialize for ResourceRetentionValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> serde::Deserialize<'de> for ResourceRetentionValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

impl schemars::JsonSchema for ResourceRetentionValue {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "ResourceRetentionValue".into()
    }

    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "A duration such as `7d`, `forever` or `immediately`",
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct BackgroundAgentsConfig {
    /// How long agents absorb a burst of change signals before processing
    #[config(default_str = "20ms")]
    pub min_debounce_interval: DurationString,

    /// Fallback period to re-check for work if a change signal is missed.
    /// With `SQLite` it also paces the polling. The flow agent wakes up at
    /// the next flow activation moment regardless of it.
    #[config(default_str = "120s")]
    pub max_listening_timeout: DurationString,

    /// Batch sizes of agents processing records in batches
    #[config(default)]
    pub batching: BackgroundAgentsBatchingConfig,

    /// Concurrency limits of agents processing records in parallel
    #[config(default)]
    pub concurrency: BackgroundAgentsConcurrencyConfig,

    /// Periodic jobs removing data nobody needs any more, each running as an
    /// agent of its own
    #[config(default)]
    pub housekeeping: BackgroundAgentsHousekeepingConfig,

    /// Delay before an agent that failed, panicked or returned early is
    /// restarted, growing with consecutive restarts. A run that lasted at
    /// least `maxDelay` resets the count
    #[config(default)]
    pub restart_backoff: RestartBackoffConfig,

    /// How long background agents and in-flight API requests get to finish
    /// on a shutdown, before they are aborted
    #[config(default_str = "10s")]
    pub shutdown_timeout: DurationString,
}

#[derive(setty::Config, setty::Default)]
pub struct BackgroundAgentsBatchingConfig {
    /// Outbox messages relayed per transaction. 0 is treated as 1
    #[config(default = 100)]
    pub outbox_messages: usize,

    /// Flow system events applied to a projection per transaction. 0 is
    /// treated as 1
    #[config(default = 100)]
    pub flow_system_events: usize,

    /// Due flows the flow agent loads at once before activating them.
    /// 0 is treated as 1
    #[config(default = 100)]
    pub flow_activations: usize,
}

#[derive(setty::Config, setty::Default)]
pub struct BackgroundAgentsConcurrencyConfig {
    /// Outbox consumers running at once, in order per producer, each holding a
    /// pooled connection: e.g. 8 with Postgres, 1 with `SQLite`. 0 is treated
    /// as 1
    #[config(default = 8)]
    pub outbox_consumers: usize,
}

#[derive(setty::Config, setty::Default)]
pub struct BackgroundAgentsHousekeepingConfig {
    /// Purge of deleted resources whose retention (`resources.retention`)
    /// ended
    #[config(default)]
    pub resource_retention: HousekeepingJobConfig,
}

impl BackgroundAgentsHousekeepingConfig {
    pub fn into_system(&self) -> Result<background_agent_host::HousekeepingConfig, InternalError> {
        Ok(background_agent_host::HousekeepingConfig {
            jobs: BTreeMap::from([(
                kamu_resources_services::RESOURCE_RETENTION_JOB_NAME.to_string(),
                self.resource_retention
                    .into_system("backgroundAgents.housekeeping.resourceRetention")?,
            )]),
        })
    }
}

/// How a housekeeping job runs
#[derive(setty::Config, setty::Default)]
pub struct HousekeepingJobConfig {
    /// Whether the job runs
    #[config(default = true)]
    pub enabled: bool,

    /// Items removed per transaction, at most 1000. 0 is treated as 1
    #[config(default = 100)]
    pub batch_size: usize,

    /// The longest pause between two passes of the job, greater than zero. A
    /// job with deadlines of its own wakes up at the nearest one, so this
    /// bounds how late it notices an earlier deadline
    #[config(default_str = "5m")]
    pub interval: DurationString,

    /// The pause between two batches while a backlog remains
    #[config(default_str = "100ms")]
    pub pause_between_batches: DurationString,
}

impl HousekeepingJobConfig {
    /// A batch binds a statement parameter per item, and `SQLite` allows
    /// 32766 per statement
    pub const MAX_BATCH_SIZE: usize = 1000;

    /// Fails naming `key`, the job's configuration key, on a value the job
    /// cannot run with
    pub fn into_system(
        &self,
        key: &str,
    ) -> Result<background_agent_host::HousekeepingJobConfig, InternalError> {
        if self.batch_size > Self::MAX_BATCH_SIZE {
            return InternalError::bail(format!(
                "{key}.batchSize must be at most {}",
                Self::MAX_BATCH_SIZE
            ));
        }
        let interval: std::time::Duration = self.interval.into();
        if interval.is_zero() {
            return InternalError::bail(format!("{key}.interval must be greater than zero"));
        }
        Ok(background_agent_host::HousekeepingJobConfig {
            enabled: self.enabled,
            batch_size: self.batch_size.max(1),
            interval,
            pause_between_batches: self.pause_between_batches.into(),
        })
    }
}

/// Delay before a retry: a function of the attempt number, from `minDelay`
/// up to `maxDelay`
#[derive(setty::Config, setty::Default)]
pub struct RestartBackoffConfig {
    #[config(default = RetryPolicyConfigBackoffType::Exponential)]
    pub backoff_type: RetryPolicyConfigBackoffType,

    #[config(default_str = "1s")]
    pub min_delay: DurationString,

    #[config(default_str = "1m")]
    pub max_delay: DurationString,
}

impl RestartBackoffConfig {
    pub fn into_system(&self) -> retry_backoff::RetryBackoff {
        retry_backoff::RetryBackoff {
            backoff_type: self.backoff_type.into(),
            min_delay: self.min_delay.into(),
            max_delay: Some(self.max_delay.into()),
        }
    }
}

impl BackgroundAgentsConfig {
    pub fn background_agent_host_config(&self) -> background_agent_host::BackgroundAgentHostConfig {
        background_agent_host::BackgroundAgentHostConfig {
            restart_backoff: self.restart_backoff.into_system(),
            shutdown_timeout: self.shutdown_timeout.into(),
        }
    }

    pub fn wakeup_listener_config(&self) -> wakeup_listener::WakeupListenerConfig {
        wakeup_listener::WakeupListenerConfig {
            min_debounce_interval: self.min_debounce_interval.into(),
            max_listening_timeout: self.max_listening_timeout.into(),
        }
    }

    pub fn outbox_agent_config(&self) -> messaging_outbox::OutboxAgentConfig {
        messaging_outbox::OutboxAgentConfig {
            batch_size: NonZeroUsize::new(self.batching.outbox_messages)
                .unwrap_or(NonZeroUsize::MIN),
            consumer_concurrency: NonZeroUsize::new(self.concurrency.outbox_consumers)
                .unwrap_or(NonZeroUsize::MIN),
        }
    }

    pub fn flow_system_event_agent_config(&self) -> kamu_flow_system::FlowSystemEventAgentConfig {
        kamu_flow_system::FlowSystemEventAgentConfig {
            batch_size: NonZeroUsize::new(self.batching.flow_system_events)
                .unwrap_or(NonZeroUsize::MIN),
        }
    }

    pub fn flow_agent_activation_config(&self) -> kamu_flow_system::FlowAgentActivationConfig {
        kamu_flow_system::FlowAgentActivationConfig {
            batch_size: NonZeroUsize::new(self.batching.flow_activations)
                .unwrap_or(NonZeroUsize::MIN),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config)]
pub struct EmailConfig {
    pub sender_address: String,
    pub sender_name: Option<String>,
    pub gateway: EmailConfigGateway,
}

impl EmailConfig {
    // Not providing `Default` to require `sender_address` when some value is
    // provided
    pub fn dummy() -> Self {
        Self {
            sender_address: String::new(),
            sender_name: None,
            gateway: EmailConfigGateway::Dummy,
        }
    }
}

#[derive(setty::Config, setty::Default)]
pub enum EmailConfigGateway {
    #[default]
    Dummy,
    Postmark(EmailConfigPostmarkGateway),
}

#[derive(setty::Config)]
pub struct EmailConfigPostmarkGateway {
    pub api_key: String,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct FlowSystemConfig {
    /// Scheduling granularity: activation times are rounded to it, and failed
    /// activations retried after it. Not a polling period
    #[config(default = 1)]
    pub awaiting_step_secs: i64,

    /// Minimal time between two runs of the same flow
    #[config(default = 60)]
    pub mandatory_throttling_period_secs: i64,

    /// Retry policies applied by default, by flow type
    #[config(default, combine(merge))]
    pub default_retry_policies: BTreeMap<String, RetryPolicyConfig>,
}

impl FlowSystemConfig {
    pub fn into_system(&self) -> kamu_flow_system::FlowAgentConfig {
        kamu_flow_system::FlowAgentConfig {
            awaiting_step: chrono::Duration::seconds(self.awaiting_step_secs),
            mandatory_throttling_period: chrono::Duration::seconds(
                self.mandatory_throttling_period_secs,
            ),
            default_retry_policy_by_flow_type: self
                .default_retry_policies
                .iter()
                .map(|(flow_type, policy)| (flow_type.clone(), policy.into_system()))
                .collect(),
        }
    }
}

#[derive(setty::Config, setty::Default)]
pub struct RetryPolicyConfig {
    pub max_attempts: Option<u32>,
    pub min_delay_secs: Option<u32>,
    pub backoff_type: Option<RetryPolicyConfigBackoffType>,
}

#[derive(setty::Config, Copy)]
pub enum RetryPolicyConfigBackoffType {
    Fixed,
    Linear,
    Exponential,
    ExponentialWithJitter,
}

impl From<RetryPolicyConfigBackoffType> for retry_backoff::RetryBackoffType {
    fn from(value: RetryPolicyConfigBackoffType) -> Self {
        match value {
            RetryPolicyConfigBackoffType::Fixed => Self::Fixed,
            RetryPolicyConfigBackoffType::Linear => Self::Linear,
            RetryPolicyConfigBackoffType::Exponential => Self::Exponential,
            RetryPolicyConfigBackoffType::ExponentialWithJitter => Self::ExponentialWithJitter,
        }
    }
}

impl RetryPolicyConfig {
    pub fn into_system(&self) -> kamu_flow_system::RetryPolicy {
        kamu_flow_system::RetryPolicy::new(
            self.max_attempts.unwrap_or(0),
            self.min_delay_secs.unwrap_or(0),
            self.backoff_type
                .map_or(retry_backoff::RetryBackoffType::Fixed, Into::into),
        )
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Webhooks
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct WebhooksConfig {
    #[config(default = kamu_webhooks::DEFAULT_MAX_WEBHOOK_CONSECUTIVE_FAILURES)]
    pub max_consecutive_failures: u32,

    #[config(default = kamu_webhooks::DEFAULT_WEBHOOK_DELIVERY_TIMEOUT)]
    pub delivery_timeout_secs: u32,

    #[config(default = false)]
    pub secret_encryption_enabled: bool,
    /// Represents the encryption key for the webhooks secret. This field is
    /// required if `secret_encryption_enabled` is `true` or `None`.
    ///
    /// The encryption key must be a 32-character alphanumeric string, which
    /// includes both uppercase and lowercase Latin letters (A-Z, a-z) and
    /// digits (0-9).
    ///
    /// # Example
    /// ```ignore
    /// let config = WebhooksConfig {
    ///     secret_encryption_enabled: true,
    ///     secret_encryption_key: Some(String::from("aBcDeFgHiJkLmNoPqRsTuVwXyZ012345")),
    ///     ..
    /// };
    /// ```
    pub secret_encryption_key: Option<String>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Search
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct SearchConfig {
    /// Indexer configuration
    #[config(default)]
    pub indexer: SearchIndexerConfig,

    /// Embeddings chunker configuration
    #[config(default = EmbeddingsChunkerConfig::Simple(EmbeddingsChunkerConfigSimple::default()))]
    pub embeddings_chunker: EmbeddingsChunkerConfig,

    /// Embeddings encoder configuration
    #[config(default = EmbeddingsEncoderConfig::OpenAi(EmbeddingsEncoderConfigOpenAi::default()))]
    pub embeddings_encoder: EmbeddingsEncoderConfig,

    /// Search repository configuration
    #[config(default = SearchRepositoryConfig::Dummy)]
    pub repo: SearchRepositoryConfig,

    #[config(default = 0.0_f32)]
    pub semantic_search_threshold_score: f32,
}

impl SearchConfig {
    pub const DEFAULT_MODEL: &str = "text-embedding-ada-002";
    pub const DEFAULT_DIMENSIONS: usize = 1536;
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config, setty::Default)]
pub struct SearchIndexerConfig {
    /// Whether incremental indexing is enabled
    #[config(default = false)]
    pub incremental_indexing: bool,

    // Whether to clear and re-index on start or use existing vectors if any
    #[config(default = false)]
    pub clear_on_start: bool,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config)]
pub enum EmbeddingsChunkerConfig {
    Simple(EmbeddingsChunkerConfigSimple),
}

#[derive(setty::Config, setty::Default)]
pub struct EmbeddingsChunkerConfigSimple {
    // Whether to chunk separately major dataset sections like name, schema, readme, or to combine
    // them all into one chunk
    #[config(default = false)]
    pub split_sections: bool,

    // Whether to split section content by paragraph
    #[config(default = false)]
    pub split_paragraphs: bool,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config)]
pub enum EmbeddingsEncoderConfig {
    OpenAi(EmbeddingsEncoderConfigOpenAi),
    Dummy,
}

#[derive(setty::Config, setty::Default)]
pub struct EmbeddingsEncoderConfigOpenAi {
    pub url: Option<String>,

    pub api_key: Option<String>,

    #[config(default = SearchConfig::DEFAULT_MODEL)]
    pub model_name: String,

    #[config(default = SearchConfig::DEFAULT_DIMENSIONS)]
    pub dimensions: usize,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(setty::Config)]
pub enum SearchRepositoryConfig {
    Dummy,
    Elasticsearch(SearchRepositoryConfigElasticsearch),
}

#[derive(setty::Config, setty::Default)]
pub struct SearchRepositoryConfigElasticsearch {
    #[config(default = "http://localhost:9200")]
    pub url: String,

    pub password: Option<String>,

    #[schemars(with = "Option<String>")]
    pub ca_cert_pem_path: Option<PathBuf>,

    #[config(default = "kamu-node")]
    pub index_prefix: String,

    #[config(default = 30)]
    pub timeout_secs: u64,

    #[config(default = false)]
    pub enable_compression: bool,

    #[config(default = SearchConfig::DEFAULT_DIMENSIONS)]
    pub embedding_dimensions: usize,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
