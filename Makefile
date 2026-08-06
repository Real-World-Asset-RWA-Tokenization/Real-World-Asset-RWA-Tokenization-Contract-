SHELL := /bin/bash
STELLAR_SECRET_KEY ?= $$STELLAR_SECRET_KEY
TOKEN_NAME ?= "Real World Asset Token"
TOKEN_SYMBOL ?= RWA
TOKEN_DECIMALS ?= 6

.PHONY: help all fmt fmt-check clippy test test-coverage wasm doc \
        cli-install cli-build cli-test cli-lint cli-coverage bash-test \
        lint shellcheck check-all \
        docker-build docker-up docker-down docker-deploy \
        deploy-testnet deploy-mainnet clean

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2}'

all: check-all ## Run the full local validation suite (same as CI)

# --- Contracts (Rust / Soroban) ---
fmt: ## Format all Rust code
	cargo fmt --all

fmt-check: ## Verify Rust formatting
	cargo fmt --all --check

clippy: ## Lint contracts (warnings denied)
	cargo clippy --workspace --all-targets -- -D warnings

test: ## Run contract unit & integration tests
	cargo test --workspace

test-coverage: ## Contract coverage (threshold: 85% lines)
	cargo llvm-cov --workspace --fail-under-lines 85

wasm: ## Build production WASM artifacts (Soroban wasm32v1-none target)
	cargo build --workspace --release --target wasm32v1-none

doc: ## Build contract docs
	RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

# --- CLI (TypeScript) ---
cli-install: ## Install CLI dependencies
	cd cli && npm install

cli-build: ## Build the CLI
	cd cli && npm run build

cli-test: ## Run CLI tests
	cd cli && npm test

cli-lint: ## Typecheck, lint and format-check the CLI
	cd cli && npm run typecheck && npm run lint && npm run format:check

cli-coverage: ## CLI coverage (threshold: 80%)
	cd cli && npm run coverage

bash-test: ## Run bash CLI unit tests (no external tools required)
	./scripts/test-rwa-cli.sh

# --- Combined checks ---
lint: clippy cli-lint ## Lint everything

shellcheck: ## ShellCheck the scripts (requires docker)
	@docker run --rm -v "$$PWD":/mnt koalaman/shellcheck:stable --severity=style /mnt/scripts/rwa-cli.sh /mnt/scripts/docker-deploy.sh

check-all: fmt-check clippy test test-coverage wasm doc cli-lint cli-test cli-build bash-test ## Mirrors the CI contracts + CLI + bash jobs (Docker job excluded)

# --- Docker ---
docker-build: ## Build the RWA CLI image
	docker build -t rwa-cli:latest .

docker-up: ## Start the local Soroban sandbox
	docker compose up -d soroban-local

docker-down: ## Stop the local Soroban sandbox
	docker compose down

docker-deploy: ## One-command local deployment (sandbox + full contract suite)
	./scripts/docker-deploy.sh

# --- Deployment ---
deploy-testnet: ## Deploy to testnet (set STELLAR_SECRET_KEY / TOKEN_* vars)
	./scripts/rwa-cli.sh deploy --name "$(TOKEN_NAME)" --symbol "$(TOKEN_SYMBOL)" --decimals "$(TOKEN_DECIMALS)"

deploy-mainnet: ## Deploy to mainnet (set STELLAR_SECRET_KEY / TOKEN_* vars)
	SOROBAN_NETWORK=mainnet ./scripts/rwa-cli.sh deploy --name "$(TOKEN_NAME)" --symbol "$(TOKEN_SYMBOL)" --decimals "$(TOKEN_DECIMALS)"

clean: ## Clean build artifacts
	cargo clean
	rm -rf cli/dist
