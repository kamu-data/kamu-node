# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!--
Recommendation: for ease of reading, use the following format:

## [x.y.z or Unreleased] - <date>
### Upstream (e.g. mention notable kamu core changes)
### Added
### Changed
### Fixed
-->

## [Unreleased]
### Upstream [kamu `epic/task-iac-stage-2`](https://github.com/kamu-data/kamu-cli/tree/epic/task-iac-stage-2)
IaC Task System Stage 2 ([#348](https://github.com/kamu-data/kamu-node/issues/348)): the resource
lifecycle.
- Deleted `VariableSet`, `SecretSet` and `Storage` resources are purged once their retention period
  ends (7 days by default), including those deleted before the upgrade. Before, they were kept
  forever
- A deleted resource keeps its name instead of being renamed to `deleted-<id>`, also for deletions
  completed before the upgrade
- Resource manifests may carry `ownerReferences`; GraphQL `SearchResourcesInput` takes `owner`
- Newly created resources show a `CreationProvenance` condition in GraphQL: who created the
  resource, and through which API
- Breaking: the GraphQL resource queries take `visibility: ResourceVisibility` (`ACTIVE` by default)
  instead of `includeDeleting`. GraphQL `totalCount` of resources includes deleted resources
- A resource manifest with an `id` and without a name updates that resource and keeps its name. A
  manifest without either is refused as `InvalidHeaders` with the code `MISSING_NAME`, instead of
  as a parse error
- While a resource is being reconciled, its previous `ReconciliationError` is no longer shown; a new
  failure shows it again
- On Postgres, creating a resource whose name another apply took at the same time failed with
  "current transaction is aborted". It is now applied as an update
- `SecretSet`: an update or deletion by another writer while a spec was being prepared was
  overwritten; the apply now fails as a concurrent modification
- Prometheus metrics of housekeeping: `housekeeping_items_removed_total`, `housekeeping_backlog` and
  `housekeeping_last_pass_timestamp_seconds`, by job
### Added
- Config: `resources.retention` sets how long deleted resources are kept, by `default` (7 days) and
  per type in `types.<Type>`; the server refuses to start on a type it does not have
- Config: `backgroundAgents.housekeeping.resourceRetention` (`enabled`, `batchSize`, `interval`,
  `pauseBetweenBatches`) runs the purge as a background agent

## [0.97.0] - 2026-12-10
### Upstream [kamu `0.274.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.274.0)
IaC Task System Stage 1 ([#348](https://github.com/kamu-data/kamu-node/issues/348)): the resource
framework foundation and supervised background agents. Includes kamu `0.273.1`.
- Resources (`VariableSet`, `SecretSet`, `Storage`) whose reconciliation or deletion is unfinished
  are processed again each time the server starts: a resource left `Reconciling` or `Deleting` by a
  crash is completed instead of staying stuck, and a transient reconciliation failure or a failed
  cleanup is retried then, instead of waiting for the next apply or delete
- The server keeps running when a background agent fails, panics or stops: the agent is logged and
  restarted after a delay that grows with each consecutive failure, while the API and the other
  agents keep working. Before, the whole server shut down. A task that panics is marked failed and
  the next task runs
- Prometheus metrics: per agent `background_agent_running`, `background_agent_restarts_total` by
  reason and `background_agent_last_failure_timestamp_seconds`
### Added
- Config: `backgroundAgents.restartBackoff` (from 1s, doubling, up to 1m by default) sets the delay
  before a failed background agent is restarted
- Config: `backgroundAgents.shutdownTimeout` (default `10s`) bounds how long in-flight HTTP requests
  and background agents get to finish on a shutdown
### Changed
- On SIGINT / SIGTERM (or the e2e shutdown route) the server stops accepting requests and gives
  in-flight requests and background agents `backgroundAgents.shutdownTimeout` to finish, instead of
  dropping the agents at once; a second signal exits immediately
- Upgraded `dill` to `0.18`; outbox message dispatchers are registered as generic components
- Minor dependency updates, aligned with kamu `0.274.0`
### Fixed
- On Postgres, a resource whose reconciliation fails on a database error now shows `Failed` (or
  `Degraded`) with that error in its status. Before, it stayed `Reconciling`, and the log showed
  only "current transaction is aborted" instead of the real cause
- Flink transforms over large inputs no longer fail with "Heartbeat of TaskManager timed out" (Flink
  engine v0.18.3)

## [0.96.0] - 2026-11-23
### Upstream [kamu `0.273.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.273.0)
IaC Task System Stage 0 ([#348](https://github.com/kamu-data/kamu-node/issues/348)): every change
to a dataset's head is a compare-and-set, and ingest, transform, sync, compaction, reset and
verification run as one job per dataset operation.
- Upgrading (breaking) clears the history of tasks and flow runs, including pending manual runs.
  Flow configurations and triggers are kept, and enabled flows are scheduled again on start
- Concurrent changes to a dataset are no longer overwritten: a task or smart protocol push whose
  dataset head moved fails with a head-moved conflict naming the expected and actual heads, and
  tasks that fail this way are retried. `POST /ingest` returns 409 in this case
- Tasks no longer retry failures that a retry cannot fix (diverged or missing remotes, denied
  commits, invalid fetch steps or data, incompatible transform schemas, unknown engines, datasets
  deleted after scheduling); network and other transient failures are still retried
- Startup jobs and background agents act as the node itself: they pass every permission check, but
  hold no account's signing key
- A dataset the caller may not read is reported as not found by every operation, so a denial does
  not reveal that a private dataset exists; a readable dataset the caller may not change fails with
  the missing permission
- Without `engine.maxConcurrency`, at most one engine per CPU core runs at a time
- Transform flows run for an input with a single record or that only advanced its watermark, and
  report `FlowDescriptionUpdateResultUpToDate` when there is nothing to do
- Compaction keeps blocks that only set a watermark or source state when they cannot be merged, and
  removes its temporary files when it ends
- Setting a watermark keeps the polling source's progress, and datasets with the same fetch step no
  longer share fetched data
- `${{ env.NAME }}` in a polling source no longer expands templates found inside a variable's value,
  and substituted values are no longer written to the debug log
- Smart protocol: a push whose metadata unpacks to more than 256 MiB is rejected; a push or pull no
  longer commits blocks whose data was not transferred; failed object downloads are retried
- `POST /ingest` returns 400 for a derived dataset, for data that does not match the schema or does
  not parse, and for an invalid `Content-Type`, instead of a server error
- Transform, ingest and compaction runs no longer leave working files behind after success
- Data types support a shorthand for optionality, e.g. `Float64?`
- GraphQL (breaking): `FlowDescriptionUpdateResultUnknown` is removed from
  `FlowDescriptionUpdateResult`
- GraphQL: `setWatermark` can return `SetWatermarkCasFailed` with the expected and actual heads
- GraphQL: `ResourceOwnerHandle.type` and `ResourceOwnerRefInput.type` fields, new `TypeRef` scalar
- OpenAPI / config schema: `AccountID` and `DatasetID` schema types renamed to `AccountDid` and
  `DatasetDid`
### Added
- Config: `protocol.smartTransferProtocol.uploadProgressInterval` (default `10s`) sets how often the
  server asks a pushing client for upload progress; keep it below the idle timeout of load balancers
### Changed
- Dependency updates aligned with kamu `0.273.0`, including DataFusion 55.3, Arrow 59.3,
  jsonwebtoken 12, jsonschema 0.63 and sqlx 0.9.1, whose `libsqlite3-sys` 0.40 fixes the bundled
  SQLite advisory RUSTSEC-2026-0459
### Fixed
- Dataset dependency graph is updated as soon as a dataset's key blocks change (e.g. a new
  `SetTransform`), not only on restart: the outbox dispatcher for dataset key block messages was
  not registered, so these messages were dropped

## [0.95.1] - 2026-11-05
### Upstream [kamu `0.272.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.272.1)
- Versioned files can be viewed and downloaded on nodes with local storage:
  `VersionedFileEntry.contentUrl` returns a short-lived URL served by the node itself
  (`GET /platform/file/download/{token}`), which works without request headers
- GraphQL (breaking): `VersionedFileEntry.content` fails with an error coded `CONTENT_TOO_LARGE` for
  files over the in-band limit. Use `contentUrl` for those
- `/query` (breaking): commitment hashes and signatures are computed over RFC 8785 (JCS) canonical
  JSON, as the ODF spec requires, so standard JCS clients can reproduce them. Commitments signed by
  earlier versions fail `/verify`
- GraphQL: `TransformInput.alias` returns the query alias the input has in `SetTransform`, not the
  input dataset's alias, and inputs keep their order. Read the dataset alias from
  `TransformInput.inputDataset`. Encoded metadata blocks (`encoded`, `blockByHashEncoded`) now match
  the stored block
### Added
- `versionedFiles.maxInBandContentSizeInBytes` config (default 10 MiB) limits the size of files
  returned in-band by `VersionedFileEntry.content`. `/ui-config` returns it as
  `versionedFiles.maxInBandContentSizeInBytes`

## [0.95.0] - 2026-11-02
### Upstream [kamu `0.272.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.272.0)
- GraphQL: `MetadataChain.blocks` takes an optional `filter` that selects blocks by event type and by
  block hash prefix; `totalCount` and `pageInfo` count only the matching blocks
- GraphQL: `DatasetMetadata.currentWatermark` accepts an optional `head` and returns the watermark as of
  that block
- GraphQL: `DatasetEnvVarsMut.createEnvVariable` adds a dataset environment variable or secret, and returns
  `CreateDatasetEnvVarResultAlreadyExists` instead of overwriting an existing key
- GraphQL (breaking): the enum taken by `DatasetMetadata.metadataProjection` is renamed from
  `MetadataEventType` to `MetadataProjectionEventType`. `MetadataEventType` now lists every metadata event
  type and is used by the `MetadataChain.blocks` filter
- `/query` and `/verify` no longer fail with "Response signing is not enabled" on nodes without a signing
  key. Only queries that request a `Proof` need the key
- GraphQL: `AccountFlowRuns.listDatasetsWithFlow` includes datasets whose only flows are webhook
  deliveries; `AccountFlowRuns.listFlows` returns no flows for an account without datasets, instead of the
  flows of all accounts
- Dataset environment variables: invalid keys, empty or too long values, and too many entries are
  reported as typed results instead of "Internal error"; variables with keys the current naming rules
  reject no longer block editing the others; concurrent edits no longer silently overwrite each other
### Added
- `/ui-config` returns `webhooks.loopbackTargetsOnly`, so the Web UI validates webhook target URLs by the
  same rule as the node (always `false` in the API server)
### Changed
- Minor dependency updates, aligned with kamu-cli; e2e test macros use `syn` 3
- `cargo deny`: `axum`, `hyper` and `rustls` are denied in multiple versions; dropped the `OpenSSL`
  license and the `ring` license clarification; ignored the `crypto-bigint` 0.5 advisory
  (RUSTSEC-2026-0387), pulled in via `alloy`, until an `alloy` release moves off it

## [0.94.0] - 2026-10-22
### Upstream [kamu `0.271.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.271.0)
- Updated to ODF spec v0.42.1
- GraphQL (breaking): `AccountHandle` is renamed to `ResourceOwnerHandle` and `AccountRefInput` to
  `ResourceOwnerRefInput`, following ODF
- GraphQL (breaking): removed account-wide flow pausing: the `Account.flows.triggers.allPaused` query and
  the `pauseAccountDatasetFlows` and `resumeAccountDatasetFlows` mutations. Pause and resume flows per
  dataset instead
- GraphQL: `DatasetMetadata.currentDownstreamDependenciesCount` returns the number of direct downstream
  datasets, including private ones for accounts that can maintain the dataset
- Resources: deleting a resource takes two steps, `Deleting` until its controller has cleaned up, then
  `Deleted`. Resources being deleted are hidden unless asked for with `includeDeleting`. GraphQL
  `ResourceHeaders` has `statusGeneration` and `deletionRequestedAt`, `ResourcePhase` has `DELETING` and
  `DELETED`
- Resources (breaking): status conditions follow ODF. The `Ready` and `Reconciling` conditions are gone; a
  failed reconciliation or cleanup is reported by the ODF `ReconciliationError` condition. Stored statuses
  are migrated
- Resources: updates or deletion during a running reconciliation no longer fail it with an internal error
- Webhooks: `DATASET.REF.UPDATED` deliveries track the last head the receiver accepted, so updates missed
  right after subscribing, while paused or unreachable, or while the node was down are delivered once the
  subscription is active again. After upgrading, a subscription may get one delivery covering changes since
  its last accepted one
- Deleting a dataset also removes the flows of its webhook subscriptions
- The local disk cache of S3 metadata blocks writes entries atomically, so a failed or interrupted download
  no longer leaves a truncated block that breaks the node until the cache is cleared
- Webhooks: create and update subscription use cases depend on `WebhooksConfig`, which has a new
  `loopback_targets_only` option (disabled in the API server)
- SQL: `to_table()` reads only the datasets the query lists, at the query's pinned blocks; datasets in
  subqueries inside expressions (`EXISTS`, `IN (SELECT ...)`, scalar subqueries) are found
- `ChangelogStream` and `UpsertStream` ingest keep the input order of records
- Collection updates are committed as a single block; concurrent uploads to a versioned file fail with a
  conflict instead of creating duplicate versions
- New database migrations: webhook watermarks (with backfill), resource status events, resource deletion
  requests, and the `ReconciliationError` condition
### Security
- Dropped the `use-rustls` feature of `rumqttc` (MQTT ingest only connects over plain TCP), which removes
  vulnerable `rustls-webpki 0.102` (RUSTSEC-2026-0382) and unmaintained `rustls-pemfile` from the build
- Updated `rustls`, `rustls-webpki` (0.103.16), `num-modular` and other dependencies for security alerts
- `cargo deny`: removed advisory ignores that no longer apply; ignored the unmaintained `basic-toml`
  advisory (RUSTSEC-2026-0374), used by `askama` for its `askama.toml` configuration

## [0.93.0] - 2026-10-12
### Upstream [kamu `0.270.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.270.0)
- Flows: configuration and trigger changes apply to an already waiting flow, not only the next one: ingest,
  compaction and reset options and the retry policy apply until the first task is formed, a changed schedule
  moves a waiting scheduled flow, a changed batching rule re-evaluates a derived flow waiting for inputs,
  and a stop policy already reached stops the trigger at once
- GraphQL: new `FlowEventRetryPolicyModified` flow history event; every schema type, field and enum value
  is documented
- Flow triggers, configurations, tasks and webhook subscriptions are loaded and saved in bulk instead of
  one round-trip per item
- Storage quotas no longer apply to admin accounts
- GraphQL (breaking): `AccountQuotasUsageStorage.limitTotalBytes` is nullable, null when storage is unlimited
- Pull or push into an existing dataset with a different ID fails with "Source and destination are different
  datasets" instead of a misleading divergence or invalid interval error
- GraphQL: `CollectionProjection.entries(maxDepth)` above 64 returns an error instead of crashing the request
- SQLite: indexing more than ~5,400 new blocks at once no longer fails with "too many SQL variables";
  new migration `resource_ids_text_to_blob` repairs resource IDs stored as text by v0.267.0 migrations
- Upgraded to `datafusion v55`, `arrow v59` and `sqlx v0.9`
### Changed
- Upgraded Rust toolchain to `nightly-2026-10-09`
- TLS-related dependencies are configured in one place (`aws-lc-rs`, webpki root certificates)
### Fixed
- API server: panics return a 500 response with CORS headers, so browser clients see the error instead of
  a failed request without details

## [0.92.0] - 2026-10-06
### Upstream [kamu `0.269.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.269.0)
- Flows: GraphQL lists the flows a completed flow started downstream (`FlowEventCompleted.downstreamFlows`,
  `Flow.downstreamFlows`), including history recorded before this release
- GraphQL (breaking): `FlowActivationCauseDatasetUpdate.dataset` is nullable (null when the dataset was deleted
  or is not readable by the caller), with the new `datasetId` always set; `DependencyDatasetResult` and its
  variants are renamed to `DatasetAccessResult`, `DatasetAccessResultAccessible` and `DatasetAccessResultNotAccessible`
- Outbox and flow-system event delivery on Postgres wait for older in-flight transactions to commit before moving
  past them, so a long transaction delays delivery instead of risking a skipped message
- Concurrent modifications of flow triggers, flow configurations, account quotas and resources are detected
  instead of one writer silently overwriting the other
- Enabling a transform trigger detects inputs whose history was rewritten while the trigger was off
- Numerous flow system fixes: history of flows activated by deleted upstream datasets, pending reactive triggers
  after restart, configurations of deleted datasets, retry policy overflows, webhook delivery panics
- New Postgres and SQLite migrations: `flow_binding_events_prev_event_id`, `account_quota_events_prev_event_id`,
  `flow_activation_links` and `flow_activation_links_backfill` (backfills links from existing flow history)
### Changed
- Stricter Clippy policy: `match_wildcard_for_single_variants`, `wildcard_enum_match_arm` and
  `allow_attributes_without_reason` are enforced workspace-wide
- `Cargo.toml` files are sorted with `cargo-sort` and formatted with `taplo`, enforced in CI (`make fmt`, `make lint-cargo-toml`)
- Post-migration database schema dumps are kept in `resources/db/` (`make resources-db-schema`)

## [0.91.0] - 2026-10-01
### Upstream [kamu `0.268.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.268.1)
- Task and flow agents no longer poll: Postgres LISTEN/NOTIFY, SQLite incremental polling
  (requires new Postgres migrations `tasks_listen_notify` and `flows_listen_notify`)
- Prometheus metrics for background agents
- Outbox consumers run with bounded concurrency
### Changed
- **Breaking config change:** background agents are configured in one top-level `backgroundAgents` section:
  - `minDebounceInterval` (default `20ms`) and `maxListeningTimeout` (default `120s`) replace
    the per-agent settings in `outbox` and `flowSystem.flowSystemEventAgent`
  - `batching.outboxMessages`, `batching.flowSystemEvents` and `batching.flowActivations` (default `100` each)
    replace `outbox.batchSize` and `flowSystem.flowSystemEventAgent.batchSize`
  - `concurrency.outboxConsumers` (default `8`) limits outbox consumers handling messages at once
  - `flowSystem.taskAgent` is removed
  - `flowSystem.flowAgent.*` settings moved one level up to `flowSystem.*`
- `database.maxConnections` defaults to `20` connections
- Upgraded `dill` to `0.17` and `opentelemetry` to `0.33`

## [0.90.0] - 2026-09-19
### Upstream [kamu `0.267.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.267.0)
- Resource system!

## [0.89.0] - 2026-08-19
### Upstream [kamu `0.266.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.266.1)
- Harden account registration: provisioning and DID secrets

## [0.88.0] - 2026-07-28
### Upstream [kamu `0.265.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.265.0)
- Flatbuffers encoding alignment fix
- Transfer protocols that preserve binary layout of synced metadata blocks
- Upgrade to `datafusion v54.1`

## [0.87.0] - 2026-06-29
### Upstream [kamu `0.264.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.264.0)
- HTTP endpoint for signing EIP-712 typed data
- Identity: secondary Secp256k1 private key

## [0.86.4] - 2026-05-30
### Upstream [kamu `0.263.3`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.263.3)
- Observability of HTTP and DB transactions under client connection resets

## [0.86.3] - 2026-05-27
### Upstream [kamu `0.263.2`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.263.2)
### Fixed
- S3 PutObject hangup issue when invoked from /ingest API

## [0.86.2] - 2026-05-23
### Fixed
- Oracle crashing periodically with "block range extends beyond current head block" error 

## [0.86.1] - 2026-05-20
### Upstream [kamu `0.263.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.263.1)
- Elasticsearch: added ID escaping for API requests

## [0.86.0] - 2026-05-16
### Upstream [kamu `0.263.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.263.0)
- Support for ODF schemas in polling and push sources
- **Breaking:** In manifests and GQL the `ReadStep::schema` field now carries ODF schema format while old schema is now available as `ddlSchema`

## [0.85.0] - 2026-03-19
### Upstream [kamu `0.261.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.261.0)
### Added
- Implemented flexible flow listing ordering at service level + 2 high-level ordering modes in GQL API.
### Changed
- ReBAC relation and dataset property updates now suppress redundant outbox messages and downstream dataset search reindexing when the effective authorization state remains unchanged.
- Several major dependency upgrades
- Latest Rust nightly toolchain (March 19th, 2026)

## [0.84.1] - 2026-03-04
### Upstream [kamu `0.260.2`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.260.2)
### Added
- Search reset endpoint now allows specifying particular index names
### Changed
- Improved Outbox processing:
  - Replaced the busy-loop polling with a Postgres NOTIFY/LISTEN mechanism.
  - Optimized message fetching using boundary-based lookups (tx_id, message_id), with tx_id as the primary ordering criterion.
  - Improved burst handling: the outbox now processes multiple consecutive batches upon awakening to clear backlogs faster.
  - The outbox scheduler now ignores currently failing consumers to prevent processing stalls and head-of-line blocking.
  - Implemented a mandatory catch-up phase before entering the main event loop.

## [0.84.0] - 2026-02-17
### Upstream [kamu `0.260.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.260.0)
### Added
- Flow states UX enhancements:
  - indicating if flow is currently running (tracking "running_since" field)
  - remembering when flow was manually paused (tracking "paused_at" field)
  - state listings should not include UNCONFIGURED processes by default, only if those are requested explicitly
  - manual healing of flow process auto-resumes stopped trigger
  - rollups support similar filters as listings

## [0.83.0] - 2026-02-12
### Upstream [kamu `0.259.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.259.1)
### Fixed
- Hotfix: broken dataset secrets feature after Setty update

## [0.82.0] - 2026-02-09
### Upstream [kamu `0.258.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.258.0)
### Added
- Generating config JSON Schemas and Markdown readmes

## [0.81.2] - 2026-01-30
### Upstream [kamu `0.257.3`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.257.3)
### Changed
- Hotfix ReBAC->DatasetSearchUpdater path

## [0.81.1] - 2026-01-29
### Upstream [kamu `0.257.2`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.257.2)
### Changed
- Hybrid search flow enhancements and hotfixes

## [0.81.0] - 2026-01-27
### Upstream [kamu `0.257.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.257.1)
### Added
- Elasticsearch solution supports security aspects
- Elasticsearch solution now supports vector (semantic) and hybrid search
### Changed
- Enhancements to textual search: clearly modeling search intent, boosting support
### Fixed
- Hotfix: do not put empty dataset documents into Elasticsearch during full reindexing.
- Hotfix: improved handling of `skipDatasetsWithNoDescription` and `skipDatasetsWithNoData` options when 
   processing incremental updates to datasets search indices
- Hotfix: handling 404 error from Elasticsearch when requesting non-existing document by ID
- Requests with invalid/expired tokens now returns unauthorized response

## [0.80.1] - 2026-01-17
### Upstream [kamu `0.256.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.256.1)
### Added
- `SearchIndexerConfig` is respected both by natural and full-text search engine
- Ability to disable incremental full-text search indexing via config option
### Changed
- Upgraded core to `datafusion v52`
- Upgraded to `kamu-engine-datafusion v0.9.0` based on latest `datafusion`

## [0.80.0] - 2026-01-08
### Upstream [kamu `0.256.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.256.0)
### Added
- Prototype of full-text search capabilities based on Elasticsearch

## [0.79.2] - 2026-01-06
### Upstream [kamu `0.255.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.255.1)
### Changed
- Upgraded dill crate to `0.15` version

## [0.79.1] - 2025-12-09
### Upstream [kamu `0.254.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.254.1)
### Fixed
- Fixed bug in applying projected offsets for flow states in a situation when a 
  delayed transaction commits events with higher event IDs than later started transactions, 
  and they all are in the same fetched bulk

## [0.79.0] - 2025-12-05
### Upstream [kamu `0.254.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.254.0)
### Added
- GQL: set_trigger allows to schedule HARD_COMPACTION flows
- odf::DataSchema now supports a diff() method that allows detailed 
    comparisons between two schemas
- SetDataSchema event adds a limited supports for schema migrations, allowing to extend the schema with new optional columns
### Changed
- Refactoring: ResolvedDataset and DatasetRegistry moved to kamu-datasets domain
- Experiment: Introduce WriteCheckedDataset and ReadCheckedDataset types, clearly indicating the access check on the resolved dataset was already performed
### Fixed
- Flow events now processed transactionally
- GraphQL endpoint errors now properly trigger transaction rollback

## [0.78.1] - 2025-11-24
### Upstream [kamu `0.253.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.253.1)
- Fixed: GQL: usage section contains size measure unit

## [0.78.0] - 2025-11-24
### Upstream [kamu `0.253.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.253.0)
- Added retries for collection `entry` operations
- Added new GQL methods to view account dataset statistic

## [0.77.4] - 2025-11-11
### Upstream [kamu `0.252.4`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.252.4)
- Refactor: QueryService was split on 3 parts (queries, schema, and session context builder)
2 extracted use cases (get schema and query data), clearly separating security checks from core operations
- Concurrent execution for OSO checks and related resource loads when N datasets are requested simultaneously
- KamuSchema: try reusing pre-resolved dataset, if hint is externally provided
- Improved telemetry for entity loaders and spawned load tasks
- Dataset statistics is now processed correctly without cached metadata

## [0.77.3] - 2025-11-10
### Upstream [kamu `0.252.3`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.252.3)
- Refactor: replaced delete_account_by_name() with delete_account_by_id() across repositories and services (#1442).
Work with account and dataset names is fully case-insensitive, as required by ODF specification (#1442).
- Improved handling of nullable / optional data types:
    - Ingest merge strategies now preserve the optionality of columns
    - Data writer will attempt to coerce column optionality, returning errors if input data contains nulls in a required field
- Login method returns invalid credential error when login is invalid account name.

## [0.77.2] - 2025-11-04
### Upstream [kamu `0.252.2`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.252.2)
- Dataset increment now stored in flow task result to increase flow loading performance
### Fixed
- Executing init script for predefined accounts in parallel. Solves a noticeable slowdown 
   of CLI commands in multi-tenant workspaces
- Fixed S3 bucket listing issue when the number of child objects exceeds 1,000 records.   
- GQL: Performance: first introduction of data loaders for accounts and datasets.

## [0.77.1] - 2025-10-30
### Upstream
- Hotfix from [kamu `0.252.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.252.1)

## [0.77.0] - 2025-10-30
### Upstream
- Metadata blocks about data (`AddData`, `ExecuteTransform`) are now indexed in the database
  [kamu `0.252.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.252.0)
### Fixed
- Log warning instead of error for flow_trigger_event loading if record not found

## [0.76.3] - 2025-10-28
### Upstream
- Fixes from [kamu `0.251.2`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.251.2)
- Ingest flow changes from [kamu `0.251.3`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.251.3)
### Changed
- Upgraded Rust toolchain to the latest version

## [0.76.2] - 2025-10-20
### Added
- New `secretEncryptionKey` value to config to store encrypted webhook subscription secrets

## [0.76.1] - 2025-10-20
### Upstream
Hotfixes in [kamu `0.251.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.251.1)

## [0.76.0] - 2025-10-16
### Upstream
Upgraded to [kamu `0.251.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.251.0)
### Added
- Flow process state projection model and GQL API (individual flow badges, dashboard cards):
   - Flow process is a sequence of flow runs, and it's state is automatically projected
   - Flow badges are statuses of flow processes (primary process + associated webhook channels)
   - Flow dashboards are sortable and filterable card lists with pagination support
       that represent multiple automated flow runs and facilitate
       effective monitoring and triaging activities for the platform
   - Unaffected with manual launches, only represent automated processes
   - Higher level integration events model, which replaces `FlowProgressMessage`:
      - Notify about detected flow failure
      - Notify about change of flow process effective state
      - Notify separately about automatic stops (too high failure rate or unrecoverable error)
   - Projection decides on auto-stopping triggers and whether to schedule next periodic flows
   - Flow agent only invokes success propagation on task completion, and does not interfeer with scheduling logic.
   - Introduced `FlowEventCompleted` event that wraps the flow, and transports outcome + late activation causes
- Internal event-sourcing projection mechanism within the flow system:
   - Follows changes of 3 original event streams (flow configs, triggers, and runs)
   - Shared event identifiers between events of the source streams
   - Union-based view of merged flow stream (without physical copying)
   - Synchronizes projections based on the merged event stream
   - Postgres:
      - guaranteeing proper event ordering via transaction identifiers tracking
      - utilized LISTEN/NOTIFY mechanism to propagate changes
   - Sqlite: incremental listening timeout approach, no risk of event ordering issues
   - In-memory: using broadcast signals to notify about new events
   - Flow agent tests are now based on the similar projection mechanism instead of query snapshots
- Introduced abstraction for background agents: API server creates a collection of Tokio tasks
    instead of directly listing particular agents.
- Introduced automated outbox wiping procedure in Postgres   
### Changed
- Optimized database indices after large flow system refactoring
- Removed obsolete "allPaused" operation from triggers at dataset level
- Tests: refactoring - extracted common GQL harnesses for all flow tests
### Fixed    
- SQLX: avoid using untyped row interfaces like sqlx::Row|SqliteRow|PgRow


## [0.75.1] - 2025-09-25
### Fixed
- Introduced `engine.datafusionEmbedded.useLegacyArrowBufferEncoding` option that makes embedded `datafusion` batch query engine use contiguous buffer encoding (e.g. `Utf8` instead of `Utf8View`) for compatibility with older FlightSQL clients.

## [0.75.0] - 2025-09-24
### Upstream
- Upgraded to [kamu `0.249.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.249.0)
  - **Changed:** 
    - ([kamu-cli#1372](https://github.com/kamu-data/kamu-cli/pull/1372)): GQL: Performance improvement via query vectorization for APIs:
      - `Dataset::by_ids()`;
      - `DatasetMut::by_ids()`;
      - `Account::by_ids()`;
      - `AccountMut::by_ids()`.
    - Improved compatibility with EVM-based sources
    - Upgraded to `datafusion v50`
    - ([kamu-cli#1384](https://github.com/kamu-data/kamu-cli/pull/1384)) `GQL: Dataset::metadata().current_push_sources`: significant speed-up through iteration 
      over key blocks stored in the database 
    - ([kamu-cli#1384](https://github.com/kamu-data/kamu-cli/pull/1384)) General iteration optimizations based on the dataset type (root, derived). 
      Ability to disable hints during iteration.
    - ([kamu-cli#1384](https://github.com/kamu-data/kamu-cli/pull/1384)) `SearchActivePushSourcesVisitor`, `SearchActivePollingSourceVisitor`: accounting for the evolution of data 
      sources.

## [0.74.1] - 2025-09-12
### Upstream
- Upgraded to [kamu `0.248.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.248.1)
  - **Fixed:**
    - Crash on writing datasets with `List` field type

## [0.74.0] - 2025-09-09
### Upstream
- Upgraded to [kamu `0.248.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.248.0)
  - **Added:**
    - Introducing ODF Schema per [ODF RFC-016](https://github.com/open-data-fabric/open-data-fabric/blob/master/rfcs/016-odf-schema.md)
      - New schema format is supported in GQL and REST endpoints
    - Initial support for `ObjectLink` extended type per [ODF RFC-017](https://github.com/open-data-fabric/open-data-fabric/blob/master/rfcs/017-large-files-linking.md)
      - Allows use of `ObjectLink[Multihash]` type in root datasets
      - Ingest will perform validation that linked objects exists in the data repository (i.e. must be uploaded first)
      - Ingest will produce an error on dangling reference and invalid `multihash` values
      - The summary of linked objects count and sizes will be written to `AddData` event under `opendatafabric.org/linkedObjects` attribute
    - GQL: Introduced `currentArchetype` endpoint
    - GQL: `Auth::relations()` for getting ReBAC triplets for debugging purposes.
    - GQL: Vectorized access endpoints `Accounts::byIds`, `Accounts::byNames`, `Datasets::byIds`, `Datasets::byRefs`
    - GQL: `Account::ownedDatasets` for accessing datasets owned by an account
    - GQL: `Account::me` for accessing current account
  - **Changed:**
    - `inspect schema` now defaults to ODF schema instead of DDL
    - `SetDataSchema` events are now populated with ODF schema, with raw arrow schema deprecated
    - `VersionedFile` and `Collection` dataset archetypes are now created with pre-defined schema that uses new `Did` and `ObjectLink` logical types
    - GQL: `asVersionedFile` and `asCollection` endpoints now use `kamu.dev/archetype` annotation to check the dataset archetype
      - COMPATIBILITY: The existing datasets need to be migrated by applying new schema via commit API in order to be correctly recognized
    - dep: `ringbuf` updated from `0.3` to `0.4`.
    - Flows: each input contribution to batching rule is reflected as an update of start condition,
       so that flow history may show how many accumulated records were present at the moment of each update
    - GQL: `Search::query()`: case insensitive search.
  - **Fixed:**
    - Crash when multiple unlabeled webhook subscriptions are defined within the same dataset
    - Restrict dataset creation with duplicate transform inputs.

## [0.73.0] - 2025-08-28
### Added
- Upgraded to [kamu CLI `0.247.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.247.0)
- Extended support for webhook delivery errors, differentiating between:
    - connection failure
    - response timeout
    - bad status code in response
- Improved handling of task failures in the flow system:
    - differentiating between Paused (by user) and Stopped (automatically) flow triggers
    - a flow trigger is stopped after a failed task, if a configured stop policy is violated:
        - N consecutive failures (N >= 1)
        - never (schedules next flow regardless of failures count)
    - GQL API to define stop policy for a flow trigger
    - webhook subscriptions are automatically marked as Unreachable if a related flow trigger is stopped
    - GQL API to reactive webhook subscription after becoming Unreachable
    - task errors can be classified as "recoverable" and "unrecoverable":
        - retry policy is not applicable when encountering an unrecoverable error
        - similarly, flow trigger is immediately disabled when encountering an 
          unrecoverable error, regardless of stop policy associated
        - recoverable errors are normally related to infrastructural and environment issues 
            (i.e., unreachable polling source address, failing to pull image, webhook delivery issue)
        - unrecoverable errors are related to logical issues, and require user corrections
            (i.e. bad SQL in a query, bad schema, referencing unexisting secret variable)
### Changed
- Revised meaning of flow abortion:
    - flows with scheduled trigger abort both the current flow run, and pause the trigger
    - flows with reactive trigger abort current run only
- Refactoring:
  - Added new `UpdateAccountUseCase` and replace usage of similar methods
  - `PredefinedAccountRegistrator` now uses `UpdateAccountUseCase` methods instead of `AccountService` methods
- Moved versioned file logic from GQL level to `use_case`
- Collection datasets will ignore add and move operations that don't change the entry path, ref, or extra attributes and return `CollectionUpdateUpToDate`
### Fixed
- Derived datasets transform event correctly resolved with unaccessible inputs

## [0.72.1] - 2025-08-20
### Fixed
- Bug fixes in flow system (first deployment feedback)
  ([kamu CLI `0.246.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.246.1)):
  - Improved idempotence of flow sensors registration for transform and webhook flows
  - Flow triggers not issuing duplicate update events unless their pause status or rule is actually modified
  - Flow agent should not attempt startup recovery until dependency graph is loaded
  - Extended telemetry for flow dispatchers and sensor operations

## [0.72.0] - 2025-08-20
### Added
- Webhooks are integrated into the Flow system, and support retries
  ([kamu CLI `0.246.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.246.0)):
  - Webhook delivery is now a kind of a flow
  - Webhook delivery for dataset updates is associated with datasets, 
    thus can be filtered in the flow history as related to the dataset,
    so that updates and notifications are visible on the same page in the execution order
  - Enabling, pausing, resuming webhooks is mapped to flow trigger operations
  - Webhook payload is formed at the moment of task scheduling, thus can buffer multiple
     intermediate updates to the interested dataset
  - The updates to the interested datasets that arrive after a webhook task is scheduled
     initiate next execution of the flow, which would run immediately after the current one
     with respect of standard throttling conditions
  - Webhook payload for dataset updates indicates whether a breaking change has happened
  - GQL support for webhook-related flows
  - Webhook deliveries are retryable by default (via a system-wide policy setting)
### Changed
- Batching rules for derived datasets have been revised and extended:
  - Immediate (activate on first input trigger unconditionally) vs Buffering mode (non-zero records count, timeout)
  - Explicit configuration whether the derived dataset should be reset to metadata if input has a breaking change
  - Compaction and reset flows no longer consider ownership boundaries, and affect downstream datasets with enabled updates
  - No more "recursive" options in compaction and reset flows. Propagating breaking change according to general rules instead.
- Refactoring: flow system is fully decoupled from specific resource domains, and concentrates on orchestration logic only:
  - Flow trigger instances converted into more abstract "activation cause" objects indicating source of change
     and basic change properties (new data, breaking change)
  - Flow scopes became type-erased JSON objects, with type-specific interpreters of attributes encapsulated in adapters
  - Dataset-specific details of resource changes encapsulated in the adapter:
     - supporting 4 types of sources for datasets: upstream flow, http ingest, smart protocol push, external change detection
  - Introduced concept of dynamic flow sensors:
     - Sensors are responsible for reacting to resource changes in flow type specific manner
     - Sensor for derived datasets listens for input changes and decides on executing trasnform vs reset to metadata flow
     - Sensor for webhooks dataset updates listen to monitored dataset, and schedule webhook delivery flows
     - Sensors lifetime is bound to enabled periods of flow triggers
     - Sensor dispatcher maintains dependencies between sensors and input events
  - Transform flows are no longer launched at startup or at trigger enabling point unless there is new input data available
  - Extracted "reset to metadata" into a separately managed flow type to avoid confusion
  - Reworked database API for the flow system to provide resource-agnostic abstraction and preserve index-level effeciency.
  - Important note: flow, task, and outbox history will be reset with this update
- Refactoring: simplified structure of webhooks domain:
  - `WebhookEvent` entity flattened into `WebhookDelivery`, since it can no longer be reused for multiple subscriptions
  - Fixed handling removal of webhook subscription while flows are pending.
  
## [0.71.4] - 2025-08-15
### Fixed
- GQL playground fix in anonymous mode: ([kamu CLI `0.245.5`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.245.5))

## [0.71.3] - 2025-08-13
### Added
- Tracing panic errors handler
### Changed
- GQL changes: ([kamu CLI `0.245.4`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.245.4))

## [0.71.2] - 2025-07-30
### Changed
- GQL changes ([kamu CLI `0.245.3`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.245.3))

## [0.71.1] - 2025-07-17
### Fixed
- Performance hotfix in flows listing ([kamu CLI `0.245.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.245.1))

## [0.71.0] - 2025-07-17
### Added
- Flow system extended with retry policy support ([kamu CLI `0.245.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.245.0)):
  - Retry policy model: includes number of attempts, base delay, and four delay growth functions
  - Retry policies can be associated with flow configurations
  - A retry policy snapshot is selected for each scheduled flow. If defined, it's used to relaunch a failing task after calculating the appropriate delay based on the configured policy
  - GQL API extensions for retry policies, along with related task-level and flow-level attributes to populate the UI.
### Changed
- Optimized GQL API for flow listings by including already resolved `SetPollingSource` and `SetTransform` event copies into flow descriptions, eliminating the need for costly secondary queries from the UI.
- Significantly reworked flow configuration and triggering GQL API for improved ease of use and maintainability

## [0.70.1] - 2025-07-15
### Fixed
- Added migrations to modify flow events ([kamu CLI `0.244.2`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.244.2))

## [0.70.0] - 2025-07-11
### Fixed
- Fixed the subject in the password change notification email.
- SQLite-specific crashes on account flow listings ([kamu CLI `0.243.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.243.1))
### Changed
- Major refactoring of flow & task systems ([kamu CLI `0.243.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.243.0))
### Added
-  New configuration property `allow_anonymous` which is true by default. And turnoff anonymous mode for API endpoints ([kamu CLI `0.244.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.244.0))

## [0.69.4] - 2025-06-20
### Fixed
- `PredefinedAccountsRegistrator`: during account synchronization, update password hash as well ([kamu CLI `0.241.3`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.241.3)).

## [0.69.3] - 2025-06-19
### Added
- Config: `AuthConfig` section extended with `password_policy` parameter group.

## [0.69.2] - 2025-06-19
### Added
- GQL: `AccountMut::modifyPasswordWithConfirmation()` ([kamu CLI `0.242.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.242.0)).
### Changed
- Upgraded to `datafusion v48`.

## [0.69.1] - 2025-06-06
### Added
- GQL: Account Renaming API ([kamu CLI `0.241.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.241.1)).

## [0.69.0] - 2025-06-06
### Added
- Support renaming accounts via GraphQL API ([kamu CLI `0.241.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.241.0)):
  - automatically actualizes dataset entries (denormalized account names)
  - automatically updates alias files in ODF storage layer
  - properly handling account renames when it's initiated by updates to predefined configuration
### Fixed
- Missing length validation for webhook subscription labels.
- Unexpected webhook label duplication for empty labels.

## [0.68.1] - 2025-06-04
### Fixed
- Wallet-based authentication: interactive login use case support (Device Flow) ([kamu CLI `0.240.1`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.240.1)).

## [0.68.0] - 2025-06-02
### Added
- Wallet-based authentication, Phase 1 ([kamu CLI `0.240.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.240.0)).

## [0.67.0] - 2025-05-26
### Added
- Webhooks prototype ([kamu CLI `0.239.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.239.0))

## [0.66.0] - 2025-05-22
### Added
- Account Deletion API ([kamu CLI `0.238.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.238.0))

## [0.65.0] - 2025-05-14
### Added
- New REST endpoint `/system/info` and GQL endpoint `buildInfo` that return application version and build details
### Changed
- Upgraded to `datafusion v47.0.0` and latest `arrow`, `object-store`, and `flatbuffers` versions

## [0.64.0] - 2025-04-24
### Added
- Device Flow Authentication ([kamu CLI `0.235.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.235.0))

## [0.63.0] - 2025-04-23
### Changed
- Pinned version for `aws-sdk-s3` crate version before breaking changes
- Update all minor versions of other crates
- Denormalization: DatasetEntry now contains a copy of owner's account name for faster dataset handle resolutions without extra round trip to database
- Speedup of account flow runs listing

## [0.62.3] - 2025-04-22
### Changed
- Forcing warmup of dataset ids listing cache on startup

## [0.62.2] - 2025-04-21
### Fixed
- Reverted `sqlx` upgrade that breaking image build

## [0.62.1] - 2025-04-19
### Changed
- Outbox: Added new param in consumer metadata `initial_consumer_boundary` which allow new consumer to not process all messages, but start from latest one
### Fixed
- S3 get_stored_dataset_by_id operation takes advantage of in-memory datasets listing cache

## [0.62.0] - 2025-04-09
### Added
- Automatically indexing key dataset blocks in the database for quicker navigation:
   - indexing all previously stored datasets at startup
   - indexing new changes to datasets incrementally, whenever HEAD advances
- Metadata chain visiting algorithm can now use the key blocks cached in the database
   to efficiently implement iteration over key blocks, when data events are not needed
### Changed
- E2E, `kamu-node-e2e-repo-tests`: remove a `kamu-api-server` dependency 
    that did not cause the `kamu-api-server` binary to be rebuilt.
- Upgraded to latest version of `dill=0.13`.

## [0.61.1] - 2025-04-08
### Added
- New value `semantic_search_threshold_score` in search configuration which used in `UiConfiguration`

## [0.61.0] - 2025-04-08
### Added
- New `engine.datafusionEmbedded` config section allows to pass custom DataFusion settings 
    when engine is used in ingest, batch query, and compaction contexts.
- GQL: 
  - `Datasets::role()`: returns the current user's role in relation to the dataset
  - GQL: `DatasetsMut::create_empty()` & `DatasetsMut::create_from_snapshot()`: alias validation in multi-tenant mode.
### Changed
- GQL: `DatasetsMut::create_empty()` & `DatasetsMut::create_from_snapshot()`: `dataset_visibility` is now mandatory.
- `kamu push/pull` command with `--force` flag now does not allow overwriting of seed block
### Fixed
- Multiple performance improvements in batch queries to avoid unnecessary metadata scanning.

## [0.60.1] - 2025-03-31
### Fixed 
- Correct api version

## [0.60.0] - 2025-03-31
### Changed
- Trigger dependent dataset flows on Http `/ingest` and on smart transfer protocol dataset push
- `DatasetSummary` files replaced with `DatasetStatistics` stored in the database 
    and updated synchronously with the HEAD reference updates
- Statistics is automatically pre-computed for all existing datasets on first use
- `DatasetHandle` and `DatasetEntry` now contain dataset kind marker
- Provenance service and pull request planner fetch dependencies from the graph
- Implemented caching layer for `DatasetEntry` within the currently open transaction

## [0.59.0] - 2025-03-25
### Added
- Private Datasets: sharing access ([kamu CLI `0.230.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.230.0))

## [0.58.0] - 2025-03-23
### Added
- Introduced `debug` CLI command group for operational helpers
- New `debug semsearch-reindex` CLI command that allows to recreate the embeddings in the vector repository
- Semantic search:
  - More configuration options for indexing, allowing to skip datasets without descriptions or no data.
  - Overfetch is now configurable
  - Service will make repeated queries to the vector store to fill the requested results page size.
### Changed
- Flow: Updated the `BatchingRule` trigger to accept 0 for both properties(`min_records_to_await` and `max_batching_interval`), enabling dependency flow execution even when no data is added to the root dataset.
### Fixed
- HTTP & GQL API: Fixed internal error when query contains an unknown column

## [0.57.0] - 2025-03-19
### Added
- E2E: running tests also for S3 repositories
- DB-backed dataset references: they are now stored in the database, supporting transactional updates
- Ensured short transaction length in ingest & transform updates and compaction tasks.  
- Dataset Reference indexing to build the initial state of the dataset references.  
- Implemented in-memory caching for dataset references that works within the current 
### Changed
- Replaced default GraphQL playground with better maintained `graphiql` (old playground is still available)
- Improved API server web console looks
- Upgraded to `datafusion v46` (#1146)
- Dependency graph updates are improved for transactional correctness.  
- Extracted ODF dataset builders for LFS and S3 to allow for custom implementations.  
### Fixed
- Flow progress notifier is now more resilient to deleted datasets
- Use actual `base_url` in catalog configuration instead default one
- REST API: `GET /datasets/{id}` returns account data as it should 
- If dataset creation is interrupted before a dataset entry is written, 
   such a dataset is ignored and may be overwritten

## [0.56.1] - 2025-03-14
### Fixed
- Value of flow agent throttling now presented in seconds

## [0.56.0] - 2025-03-13
### Added
- Prometheus metrics: S3 ([kamu CLI `0.226.5`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.226.5))
- New `FlowSystemConfig` structure in `CLIConfig` which allows to configure `flow_agent` and `task_agent` services with next options `awaiting_step_secs` and `mandatory_throttling_period_secs`
- GQL: New natural language search API - to use this feature you'll need to configure the OpenAI API key and a [Qdrant](https://qdrant.tech/) vector database connection

## [0.55.1] - 2025-03-07
### Fixed
- Fix regression with substitution of incorrect `ServerUrlConfig` component

## [0.55.0] - 2025-03-07
### Changed
- Upgrade kamu-cli version to `0.226.4`

## [0.54.3] - 2025-02-20
### Fixed
- OData API: fixed crash when accessing private dataset ([kamu CLI `0.225.0`](https://github.com/kamu-data/kamu-cli/releases/tag/v0.225.0))

## [0.54.2] - 2025-02-20
### Fixed
- Restoring OData API tolerance to trailing slashes (kamu CLI `0.223.1`)

## [0.54.1] - 2025-02-14
### Fixed
- Added access token notifier registration

## [0.54.0] - 2025-02-13
### Added
- New access token notifier that sends an email to the user each time a new access token is created (kamu CLI `0.222.0`)
### Changed
- Upgrade kamu-cli version to `0.223.0`
  - Upgraded to `datafusion v45`
  - Upgraded to `axum v0.8`

## [0.53.1] - 2025-02-03
### Fixed
- Private Datasets: hot-fixes (kamu CLI `0.221.1`)

## [0.53.0] - 2025-01-30
### Added
- Integration of email gateway (Postmark):
   - Defined `EmailSender` crate and prototyped `Postmark`-based implementation
   - Config support for gateway settings (API key, sender address & name)
   - Applied `askoma` templating engine and defined base HTML-rich template for all emails
   - Emails are fire-and-forget / best effort
   - First emails implemented: account registration, flow failed
- GQL support to query and update email on the currently logged account
### Changed
- Emails are mandatory for Kamu accounts now:
   - predefined users need to specify an email in config
   - predefined users are auto-synced at startup in case they existed before
   - GitHub users are queried for primary verified email, even if it is not public
   - migration code for the database existing users

## [0.52.1] - 2025-01-29
### Fixed
- Corrected access rights checks for transport protocols (SiTP, SmTP)

## [0.52.0] - 2025-01-28
### Changed
- Core changes from the Private Datasets epic (kamu CLI `0.220.0`), Vol. 2

## [0.51.0] - 2025-01-20
### Changed
- Toolchain updated to `nightly-2024-12-26`
- Core changes from the Private Datasets epic (kamu CLI `0.219.1`)

## [0.50.4] - 2024-01-15
### Fixed
- Telemetry-driven fixes in flow listings (kamu CLI `0.217.3`)

## [0.50.3] - 2024-01-13
### Changed
- Batched loading of flows and tasks (kamu CLI `0.217.2`)

## [0.50.2] - 2024-01-09
### Changed
- Extend database config (kamu CLI `0.217.1`)

## [0.50.1] - 2024-01-09
### Changed
- Add missing `RemoteStatusServiceImpl` service to catalog

## [0.50.0] - 2024-01-09
### Changed
- Env var and flow API changes (kamu CLI `0.217.0`)

## [0.49.0] - 2024-12-30
### Changed
- Flight SQL authentication (see https://github.com/kamu-data/kamu-cli/pull/1012)

## [0.48.1] - 2024-12-30
### Changed
- `/verify` endpoint hot fix (kamu CLI `0.215.1`)

## [0.48.0] - 2024-12-27
### Changed
- Flow configuration separation (kamu CLI `0.215.0`)

## [0.47.0] - 2024-12-23
### Changed
- Improved FlightSQL session state management (kamu CLI `0.214.0`)

## [0.46.3] - 2024-12-21
### Fixed
- Regression in FlightSQL interface related to database-backed `QueryService`

## [0.46.2] - 2024-12-19
### Fixed
- Less aggressive telemetry for key dataset services, like ingestion (kamu CLI `0.213.1`)

## [0.46.1] - 2024-12-18
### Fixed
- Eliminated regression crash on metadata queries

## [0.46.0] - 2024-12-18
### Changed
- Upgrade kamu-cli version to `0.213.0`
  - Upgrade to `datafusion v43`
  - Upgrade to `alloy v0.6`
  - Planners and executors in key dataset manipulation services
### Fixed
- Environment variables are automatically deleted if the dataset they refer to is deleted.

## [0.45.0] - 2024-12-03
### Changed
- Upgrade kamu-cli version to `0.211.0`:
  - Dataset dependency graph is now backed with a database, removing need in dependency scanning at startup.

## [0.44.0] - 2024-11-29
### Changed
- Upgrade kamu-cli version to `0.210.0`:
  - Improved OpenAPI integration
  - Replaced Swagger with Scalar for presenting OpenAPI spec
  - `kamu-api-server`: error if specialized config is not found
  - Separated runtime and dynamic UI configuration (such as feature flags)

## [0.43.1] - 2024-11-22
### Changed
- Upgrade kamu-cli version to `0.208.1` (minor updates in data image)

## [0.43.0] - 2024-11-22
### Changed
- Introduced `DatasetRegistry` abstraction, encapsulating listing and resolution of datasets (kamu-cli version to `0.208.0`):
  - Registry is backed by database-stored dataset entries, which are automatically maintained
  - Scope for `DatasetRepository` is now limited to support `DatasetRegistry` and in-memory dataset dependency graph
  - New concept of `ResolvedDataset`: a wrapper around `Arc<dyn Dataset>`, aware of dataset identity
  - Query and Dataset Search functions now consider only the datasets accessible for current user
  - Core services now explicitly separate planning (transactional) and execution (non-transactional) processing phases
  - Similar decomposition introduced in task system execution logic
  - Batched form for dataset authorization checks
  - Ensuring correct transactionality for dataset lookup and authorization checks all over the code base
  - Passing multi/single tenancy as an enum configuration instead of boolean
  - Renamed outbox "durability" term to "delivery mechanism" to clarify the design intent

## [0.42.3] - 2024-11-22
### Fixed
- Upgrade kamu-cli version to `0.207.3` (Outbox versions)

## [0.42.2] - 2024-11-14
### Fixed
- Upgrade kamu-cli version to `0.207.1`

## [0.42.1] - 2024-11-12
### Fixed
- Correct image version

## [0.42.0] - 2024-11-12
### Changed
- Upgrade kamu-cli version to `0.207.0`

## [0.41.3] - 2024-10-30
### Changed
- Upgrade kamu-cli version to `0.206.5`

## [0.41.2] - 2024-10-28
### Changed
- Upgrade kamu-cli version to `0.206.3`:
  - GraphQL: Removed deprecated `JSON_LD` in favor of `ND_JSON` in `DataBatchFormat`
  - GraphQL: In `DataBatchFormat` introduced `JSON_AOS` format to replace the now deprecated JSON in effort to harmonize format names with REST API
### Fixed
- GraphQL: Fixed invalid JSON encoding in `PARQUET_JSON` schema format when column names contain special character
- Improved telemetry for dataset entry indexing process
- Corrected recent migration related to outbox consumptions of old dataset events

## [0.41.1] - 2024-10-24
### Changed
- Upgrade kamu-cli version to `0.206.1`:
  - `DatasetEntryIndexer`: guarantee startup after `OutboxExecutor` for a more predictable initialization 
    - Add `DatasetEntry`'is re-indexing migration

## [0.41.0] - 2024-10-23
### Added
- Introduced OpenAPI spec generation
  - `/openapi.json` endpoint now returns the generated spec
  - `/swagger` endpoint serves an embedded Swagger UI for viewing the spec directly in the running server
  - OpenAPI schema is available in the repo `resources/openapi.json` beside its multi-tenant version
- Added endpoint to read a recently uploaded file (`GET /platform/file/upload/{upload_token}`)
### Changed
- Upgrade kamu-cli version to `0.205.0`:
  - Simplified organization of startup initialization code over different components
  - Postgres implementation for dataset entry and account Re-BAC repositories
  - `DatasetEntry` integration that will allow us to build dataset indexing
  - Added REST API endpoint:
    - `GET /info`
    - `GET /accounts/me`
    - `GET /datasets/:id`

## [0.40.1] - 2024-09-24
### Changed
- Upgrade kamu-cli version to `0.203.1`:
  - Added database migration & scripting to create an application user with restricted permissions

## [0.40.0] - 2024-09-22
### Added
- Support `List` and `Struct` arrow types in `json` and `json-aoa` encodings

## [0.39.0] - 2024-09-20
### Changed
- Upgrade kamu-cli version to `0.202.0`:
  - Major dependency upgrades:
    - DataFusion 42
    - HTTP stack v.1
    - Axum 0.7
    - latest AWS SDK
    - latest versions of all remaining libs we depend on
  - Outbox refactoring towards true parallelism via Tokio spanned tasks instead of futures
### Fixed
- Re-enabled missing optional features for eth, ftp, mqtt ingest and JSON SQL extensions
- Failed flows should still propagate `finishedAt` time
- Eliminate `span.enter`, replaced with instrument everywhere

## [0.38.0] - 2024-09-19
### Added
- REST API: New `/verify` endpoint allows verification of query commitment
### Changed
- Upgrade kamu-cli version to `0.201.0`:
  - Outbox main loop was revised to minimize the number of transactions
  - Detecting concurrent modifications in flow and task event stores
  - Improved and cleaned handling of flow abortions at different stages of processing
  - Revised implementation of flow scheduling to avoid in-memory time wheel

## [0.37.1] - 2024-09-13
### Changed
- Added application name prefix to Prometheus metrics

## [0.37.0] - 2024-09-13
### Added
- API Server now exposes Prometheus metrics
- FlightSQL tracing
### Changed
- Oracle Provider Prometheus metrics names changed to conform to the convention

## [0.36.0] - 2024-09-10
### Changed
- Oracle Provider: Updated to use V2 `/query` REST API
- Oracle Provider: Added ability to scan back only a certain interval of past blocks
- Oracle Provider: Added ability to ignore requests by ID and from certain consumers

## [0.35.2] - 2024-09-09
### Fixed
- Identity config registration bug that prevented response signing from working

## [0.35.1] - 2024-09-09
### Added
- REST API: The `/query` endpoint now supports response proofs via reproducibility and signing (#816)
- REST API: New `/{dataset}/metadata` endpoint for retrieving schema, description, attachments etc. (#816)
### Changed
- Upgrade kamu-cli version to `0.199.2`
  - Hot fixes in persistent Tasks & Flows

## [0.35.0] - 2024-09-06
### Changed
- Upgrade kamu-cli version to `0.199.1`
  - Persistent Tasks & Flows
  - Database schema breaking changes
  - Get Data Panel: use SmTP for pull & push links 
  - GQL api method `setConfigCompaction` allows to set `metadataOnly` configuration for both root and derived datasets
  - GQL api `triggerFlow` allows to trigger `HARD_COMPACTION` flow in `metadataOnly` mode for both root and derived datasets  

## [0.34.1] - 2024-08-30
### Fixed
- Critical errors were not logged due to logging guard destroyed before the call to tracing

## [0.34.0] - 2024-08-30
### Changed
- Upgrade kamu-cli version to `0.198.2`
  - ReBAC: in-memory & SQLite components
  - Smart Transfer Protocol: breaking changes

## [0.33.0] - 2024-08-27
### Changed
- Upgrade kamu-cli version to `0.198.0` (address [RUSTSEC-2024-0363](https://rustsec.org/advisories/RUSTSEC-2024-0363))

## [0.32.1] - 2024-08-22
### Fixed
- Add missed `ResetService` dependency

## [0.32.0] - 2024-08-22
### Changed
- Upgrade kamu-cli version to `0.197.0`

## [0.31.1] - 2024-08-16
### Fixed
- Missing initialization issue for outbox processor

## [0.31.0] - 2024-08-16
### Changed
- Upgrade kamu-cli version to 0.195.1 (DataFusion 41, Messaging outbox)

## [0.30.0] - 2024-08-13
### Changed
- Upgrade kamu-cli version to 0.194.0 and add `DatasetKeyValueSysEnv` service if encryption key was not provided

## [0.29.2] - 2024-07-30
### Changed
- Upgrade kamu-cli version to 0.191.5 and add init of new `DatasetKeyValueService` in catalog 

## [0.29.1] - 2024-07-23
### Changed
- Exposed new `engine`, `source`, and `protocol` sections in the `api-server` config (#109)

## [0.29.0] - 2024-07-23
### Changed
- Dropped "bunyan" log format in favor of standard `tracing` JSON logs (#106)
### Added
- The `oracle-provider` now exposes Prometheus metrics via `/system/metrics` endpoint (#106)
- All apps now support exporting traces via Open Telemetry protocol (#106)
- The `api-server` now support graceful shutdown (#106)
- All apps now support `/system/health?type={liveness,readiness,startup}` heath check endpoint using Kubernetes probe semantics (#106)

## [0.28.3] - 2024-07-23
### Changed
- Make dataset env vars encryption key optional

## [0.28.2] - 2024-07-22
### Changed
- Upgraded to kamu `0.191.4`

## [0.28.1] - 2024-07-22
### Changed
- Upgraded to kamu `0.191.3`

## [0.28.0] - 2024-07-19
### Added
- Integrated the `DatasetEnvVars` service that allows configuring custom variables and secrets to be used during the data ingestion
### Changed
- Upgraded to new `rustc` version and some dependencies
- Upgraded to kamu `0.191.2`

## [0.27.4] - 2024-07-11
### Fixed
- Regression where oracle provider stopped respecting the `block_stride` config

## [0.27.3] - 2024-07-08
### Fixed
- Upgraded to kamu `0.189.7` which fixes the operation of SmTP along with database transactions

## [0.27.0] - 2024-06-28
### Added
- Integrating modes of RDS password access

## [0.26.4] - 2024-06-24
### Fixed
- Upgraded to kamu `0.188.3` which is fixing file ingestion feature

## [0.26.3] - 2024-06-20
### Fixed
- Upgraded to kamu `0.188.1` that includes a fix for transactions getting "stuck" in data queries

## [0.26.2] - 2024-06-18
### Fixed
- Fixed invalid REST response decoding by `oracle-provider`

## [0.26.1] - 2024-06-18
### Fixed
- Fixed invalid REST request encoding by `oracle-provider`

## [0.26.0] - 2024-06-18
### Changed
- Upgraded to kamu `0.188.1`
- Improve `oracle-provider`:
  - Dataset identity support
  - SQL errors and missing dataset handling
  - Reproducibility state support

## [0.25.1] - 2024-06-14
### Changed
- Upgraded to kamu `0.188.0`

## [0.25.0] - 2024-06-14
### Changed
- Oracle provider was migrated from deprecated `ethers` to `alloy` crate
- Upgraded to kamu `0.186.0`

## [0.24.0] - 2024-06-10
### Changed
- Upgraded `kamu` from `0.181.1` to `0.185.1` ([changelog](https://github.com/kamu-data/kamu-cli/blob/master/CHANGELOG.md))

## [0.23.3] - 2024-05-20
### Fixed
- Hotfix: upgrade to Kamu CLI v0.181.1 (dealing with unresolved accounts)

## [0.23.2] - 2024-05-17
### Fixed
- HTTP API: add `/platform/login` handler to enable GitHub authorization inside Jupyter Notebook

## [0.23.1] - 2024-05-17
### Fixed
- Fix startup: correct config parameter name (`jwt_token` -> `jwt_secret`)

## [0.23.0] - 2024-05-14
### Changed
- Upgraded `kamu` from `0.177.0` to `0.180.0` ([changelog](https://github.com/kamu-data/kamu-cli/blob/master/CHANGELOG.md))
- Read settings from config file, absorb:
  - `--repo-url` CLI argument
  - environment variables used for configuration

## [0.22.0] - 2024-05-02
### Added
- Introduced new `kamu-oracle-provider` component which can fulfil data requests from any EVM compatible blockchain, working in conjunction with `OdfOracle` contracts defined in [`kamu-contracts`](https://github.com/kamu-data/kamu-contracts/) repository

## [0.21.0] - 2024-04-26
### Changed
- Upgraded `kamu` from `0.176.3` to `0.177.0` ([changelog](https://github.com/kamu-data/kamu-cli/blob/master/CHANGELOG.md))
- CI improvements:
  - use `cargo-udeps` to prevent the possibility of using unused dependencies
  - use `cargo-binstall` to speed up CI jobs

## [0.20.3] - 2024-04-21
### Fixed
- Missing compacting service dependency

## [0.20.2] - 2024-04-18
### Changed
- Synchronized with latest `kamu-cli` v0.176.3

## [0.20.1] - 2024-04-17
### Fixed
- Fixed startup failure by missed DI dependency

## [0.20.0] - 2024-04-15
### Changed
- The `/ingest` REST API endpoint also supports event time hints via odf-event-time header
### Fixed
- Removed paused from `setConfigCompacting` mutation
- Extended GraphQL `FlowDescriptionDatasetHardCompacting` empty result with a resulting message
- GraphQL Dataset Endpoints object: fixed the query endpoint

## [0.19.0] - 2024-04-09
### Added
- OData API now supports querying by collection ID/key (e.g. `account/covid.cases(123)`)
### Fixed
- Fixed all pedantic lint warnings

## [0.18.3] - 2024-04-09
### Changed
- Fixed CI build

## [0.18.2] - 2024-04-09
### Fixed
- Updated to `kamu v0.171.2` to correct the CLI push command in the Data access panel

## [0.18.1] - 2024-04-09
### Changed
- Updated to `kamu v0.171.1` to correct the web link in the Data access panel

## [0.18.0] - 2024-04-05
### Changed
- Updated to `kamu v0.171.0` to put in place endpoints for the Data Access panel

## [0.17.1] - 2024-03-26
### Fixed
- Enable local FS object store for push ingest to work

## [0.17.0] - 2024-03-23
### Added
- Made number of runtime threads configurable
### Changed
- Incorporate FlightSQL performance fixes in `kamu v0.168.0`

## [0.16.3] - 2024-03-23
### Fixed
- Incorporate FlightSQL location bugfix in `kamu-adapter-flight-sql v0.167.2`

## [0.16.2] - 2024-03-20
### Fixed
- Incorporate dataset creation handle bugfix in `kamu-core v0.167.1`

## [0.16.1] - 2024-03-18
### Fixed
- Changed config env var prefix to `KAMU_API_SERVER_CONFIG_` to avoid collisions with Kubernetes automatic variables

## [0.16.0] - 2024-03-18
### Added
- Support for metadata object caching on local file system (e.g. to avoid too many calls to S3 repo)
- Support for caching the list of datasets in a remote repo (e.g. to avoid very expensive S3 bucket prefix listing calls)

## [0.15.1] - 2024-03-14
### Fixed
- OData adapter will ignore fields with unsupported data types instead of crashing

## [0.15.0] - 2024-03-14
### Added
- Experimental support for [OData](https://odata.org) protocol

## [0.14.1] - 2024-03-13
### Changed
- Updated to `kamu v0.165.0` to bring in flow system latest demo version

## [0.14.0] - 2024-03-06
### Changed
- Updated to `kamu v0.164.0` to bring in new REST data endpoints

## [0.13.3] - 2024-02-29
### Added
- Introduced a `ghcr.io/kamu-data/kamu-api-server:latest-with-data-mt` image with multi-tenant workspace

## [0.13.2] - 2024-02-28
### Change
- Updated to `kamu v0.162.1` to bring in more verbose logging on JWT token rejection reason

## [0.13.1] - 2024-02-28
### Fixed
- Startup crash in Flow Service that started to require admin token to operate

## [0.13.0] - 2024-02-28
### Changed
- Updated to `kamu v0.162.0`

## [0.12.2] - 2024-02-13
### Changed
- Upgraded Rust toolchain and minor dependencies
- Synced with `kamu` v0.158.0

## [0.12.0] - 2024-01-17
### Changed
- Upgraded to major changes in ODF and `kamu`

## [0.11.0] - 2023-11-26
### Added
- Push ingest API

## [0.10.0] - 2023-10-29
### Added
- Introduced a config file allowing to configure the list of supported auth providers

## [0.9.0] - 2023-10-26
### Added
- FlightSQL endpoint

## [0.8.0] - 2023-10-13
### Added
- Integrated multi-tenancy support: authentication & authorization for public datasets

## [0.7.0] - 2023-07-27
### Added
- Keeping a CHANGELOG
### Changed
- Integrated latest core with engine I/O strategies - this allows `api-server` run ingest/transform tasks for datasets located in S3 (currently by downloading necessary inputs locally)
