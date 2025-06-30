# List available commands
default:
    @just --list

# Build the entire workspace
build:
    cargo build --workspace

# Build in release mode
build-release:
    cargo build --release --workspace

# Run the API server
run:
    cargo run --bin api

# Run with environment variables
run-dev:
    DATABASE_URL=postgres://postgres:postgres@localhost:5432/transaction_queue \
    REDIS_URL=redis://localhost:6379 \
    RUST_LOG=transaction_queue_api=debug,tower_http=debug \
    cargo run --bin api

# Run tests
test:
    cargo test --workspace

# Run tests with output
test-verbose:
    cargo test --workspace -- --nocapture

# Format code
fmt:
    cargo fmt --all

# Run clippy
clippy:
    cargo clippy --all-targets --all-features -- -D warnings

# Run full CI checks
ci: fmt clippy test

# Start development environment with Docker
up:
    docker-compose up -d

# Stop development environment
down:
    docker-compose down

# View logs
logs:
    docker-compose logs -f

# Run database migrations
migrate:
    diesel migration run

# Reset database
db-reset:
    diesel database reset

# Generate schema
schema:
    diesel print-schema > libs/postgres_models/src/schema.rs

# Build Docker image
docker-build:
    docker build -t transaction-queue-api .

# Run load test with hey (external tool)
load-test-hey:
    hey -n 10000 -c 100 \
        -m POST \
        -H "Content-Type: application/json" \
        -d '{"account_id":"test-123","transaction_data":{"type":"test"}}' \
        http://localhost:3000/v1/transactions/submit

# Run 10k concurrent request test (Rust-based)
# Requires: docker-compose up -d && cargo run --bin api (in another terminal)
load-test:
    cargo test load_test --release -- --ignored --nocapture

# Run rate limiting test under load
# Requires: docker-compose up -d && cargo run --bin api (in another terminal)
rate-limit-test:
    cargo test rate_limit_load_test --release -- --ignored --nocapture

# Run all performance tests (requires DB + API running)
perf-tests: load-test rate-limit-test

# Complete testing workflow: start infrastructure, run tests
test-full:
    @echo "Starting databases..."
    docker-compose up -d postgres redis
    @echo "Waiting for databases to be ready..."
    sleep 5
    @echo "Running unit tests..."
    cargo test --workspace --exclude load_test --exclude rate_limit_load_test
    @echo "Note: Load tests require API to be running in another terminal"
    @echo "Run: cargo run --bin api"
    @echo "Then: just perf-tests"

# Clean build artifacts
clean:
    cargo clean

# Watch for changes and run
watch:
    cargo watch -x run

# Check code without building
check:
    cargo check --all-targets --all-features