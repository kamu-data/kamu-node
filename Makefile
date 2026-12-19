TEST_LOG_PARAMS=RUST_LOG_SPAN_EVENTS=new,close RUST_LOG=debug

POSTGRES_CRATES := ./src/e2e/app/postgres
SQLITE_CRATES := ./src/e2e/app/sqlite

KAMU_CONTAINER_RUNTIME_TYPE ?= podman

# Keep in sync with `services.postgres.image` in `.github/workflows/build.yaml`
POSTGRES_IMAGE ?= postgres:18

###############################################################################
# Formatting
###############################################################################

.PHONY: fmt
fmt:
	cargo fmt --all
	cargo sort -g -w -n
	taplo fmt

###############################################################################
# Lint
###############################################################################

.PHONY: lint
lint: lint-rustfmt lint-cargo-toml lint-repo lint-harness lint-deps clippy


.PHONY: lint-harness
lint-harness:
	python3 -m unittest discover -s scripts/agents/tests -t .


.PHONY: lint-rustfmt
lint-rustfmt:
	cargo fmt --check


.PHONY: lint-cargo-toml
lint-cargo-toml:
	cargo sort -g -w -n -c
	taplo fmt --check


.PHONY: lint-repo
lint-repo:
	cargo test -p kamu-repo-tools


.PHONY: lint-deps
lint-deps:
	cargo deny check --hide-inclusion-graph


.PHONY: check
check:
	cargo check --workspace --all-targets


.PHONY: clippy
clippy:
	cargo clippy --workspace --all-targets -- -D warnings


###############################################################################
# Lint (with fixes)
###############################################################################

.PHONY: lint-fix-clippy
lint-fix-clippy:
	cargo clippy --workspace --all-targets --fix --allow-dirty --allow-staged --broken-code


.PHONY: lint-fix
lint-fix: lint-fix-clippy fmt


###############################################################################
# Sqlx Local Setup (create databases for local work)
###############################################################################

define Setup_EnvFile
echo "DATABASE_URL=$(1)://root:root@localhost:$(2)/kamu" > $(3)/.env;
echo "SQLX_OFFLINE=false" >> $(3)/.env;
echo "KAMU_POSTGRES_IMAGE=$(POSTGRES_IMAGE)" >> $(3)/.env;
endef

define Setup_EnvFile_Sqlite
echo "DATABASE_URL=sqlite://$(1)/kamu.sqlite.db" > $(2)/.env;
echo "SQLX_OFFLINE=false" >> $(2)/.env;
endef

.PHONY: sqlx-local-setup
sqlx-local-setup: sqlx-local-setup-postgres sqlx-local-setup-sqlite

.PHONY: sqlx-local-setup-postgres
sqlx-local-setup-postgres:
	$(KAMU_CONTAINER_RUNTIME_TYPE) pull $(POSTGRES_IMAGE)
	$(KAMU_CONTAINER_RUNTIME_TYPE) stop kamu-node-postgres || true && $(KAMU_CONTAINER_RUNTIME_TYPE) rm kamu-node-postgres || true
	# Expose port 5433 to avoid conflicts with kamu-cli postgres container
	$(KAMU_CONTAINER_RUNTIME_TYPE) run --name kamu-node-postgres -p 5433:5432 -e POSTGRES_USER=root -e POSTGRES_PASSWORD=root -d $(POSTGRES_IMAGE)
	$(foreach crate,$(POSTGRES_CRATES),$(call Setup_EnvFile,postgres,5433,$(crate)))
	sleep 3  # Letting the container to start
	until PGPASSWORD=root psql -h localhost -U root -p 5433 -d root -c '\q'; do sleep 3; done
	sqlx database create --database-url postgres://root:root@localhost:5433/kamu

.PHONY: sqlx-local-setup-sqlite
sqlx-local-setup-sqlite:
	sqlx database drop -y --database-url sqlite://kamu.sqlite.db
	sqlx database create --database-url sqlite://kamu.sqlite.db
	$(foreach crate,$(SQLITE_CRATES),$(call Setup_EnvFile_Sqlite,$(shell pwd),$(crate)))

.PHONY: sqlx-local-clean
sqlx-local-clean: sqlx-local-clean-postgres sqlx-local-clean-sqlite

.PHONY: sqlx-local-clean-postgres
sqlx-local-clean-postgres:
	$(KAMU_CONTAINER_RUNTIME_TYPE) stop kamu-node-postgres || true && $(KAMU_CONTAINER_RUNTIME_TYPE) rm kamu-node-postgres || true
	$(foreach crate,$(POSTGRES_CRATES),rm $(crate)/.env -f ;)

.PHONY: sqlx-local-clean-sqlite
sqlx-local-clean-sqlite:
	sqlx database drop -y --database-url sqlite://kamu.sqlite.db
	$(foreach crate,$(SQLITE_CRATES),rm $(crate)/.env -f ;)


###############################################################################
# Test
###############################################################################

# Run all tests excluding databases using nextest and configured concurrency limits
.PHONY: test
test:
	$(TEST_LOG_PARAMS) cargo nextest run -E 'not (test(::database::)) & not test(::oracle::)'

.PHONY: test-full
test-full:
	$(TEST_LOG_PARAMS) cargo nextest run

.PHONY: test-e2e
test-e2e:
	$(TEST_LOG_PARAMS) cargo nextest run -E 'test(::e2e::) & not test(::oracle::)'

.PHONY: test-oracle
test-oracle:
	$(TEST_LOG_PARAMS) cargo nextest run -E 'test(::oracle::)'

.PHONY: test-database
test-database:
	$(TEST_LOG_PARAMS) cargo nextest run -E 'test(::database::)'

.PHONY: test-no-oracle
test-no-oracle:
	$(TEST_LOG_PARAMS) cargo nextest run -E 'not test(::oracle::)'


###############################################################################
# Generated resources
###############################################################################

.PHONY: resources
resources:
	$(TEST_LOG_PARAMS) cargo nextest run -E 'test(::resourcegen::)'


.PHONY: resources-db-schema
resources-db-schema:
	$(TEST_LOG_PARAMS) cargo nextest run -E 'test(dump_sqlite_schema) | test(dump_postgres_schema)'


###############################################################################
# Release
###############################################################################

.PHONY: release-patch
release-patch:
	cargo run -p kamu-repo-tools --bin release -- --patch

.PHONY: release-minor
release-minor:
	cargo run -p kamu-repo-tools --bin release -- --minor

.PHONY: release-major
release-major:
	cargo run -p kamu-repo-tools --bin release -- --major
