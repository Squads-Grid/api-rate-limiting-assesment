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

# Run all tests (including ignored performance tests)
test:
    cargo test --workspace -- --include-ignored

# Run all tests with output
test-verbose:
    cargo test --workspace -- --nocapture --include-ignored

# Run only non-performance tests (default behavior)
test-unit:
    cargo test --workspace

# Run only non-performance tests with output
test-unit-verbose:
    cargo test --workspace -- --nocapture

# Format code
fmt:
    cargo fmt --all

# Run clippy
clippy:
    cargo clippy --all-targets --all-features -- -D warnings

# Run full CI checks (excluding performance tests for CI speed)
ci: fmt clippy test-unit

# Run full CI checks including performance tests (requires API running)
ci-full: fmt clippy test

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
    set -a && source .env && diesel migration run --migration-dir db/migrations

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
    cargo test --test load_test --release -- test_10k_concurrent_requests --ignored --nocapture

# Run rate limiting test under load
# Requires: docker-compose up -d && cargo run --bin api (in another terminal)
rate-limit-test:
    cargo test --test load_test --release -- test_rate_limit_under_load --ignored --nocapture

# Run all performance tests (requires DB + API running)
perf-tests: load-test rate-limit-test

# Test individual components
test-integration:
    cargo test --test integration_test

test-rate-limiting:
    cargo test --test rate_limiting_test

test-queue:
    cargo test --test queue_management_test

test-edge:
    cargo test --test edge_cases_test

# Run all integration tests (non-performance)
test-all-integration: test-integration test-rate-limiting test-queue test-edge

# Validate implementation completeness (all critical tests)
test-validate:
    @echo "🧪 Validating implementation completeness..."
    @echo "Running integration tests..."
    cargo test --test integration_test -- --nocapture
    @echo "✅ Integration tests passed"
    @echo "Running rate limiting tests..."
    cargo test --test rate_limiting_test -- --nocapture
    @echo "✅ Rate limiting tests passed"
    @echo "Running queue management tests..."
    cargo test --test queue_management_test -- --nocapture
    @echo "✅ Queue management tests passed"
    @echo "Running edge case tests..."
    cargo test --test edge_cases_test -- --nocapture
    @echo "✅ Edge case tests passed"
    @echo ""
    @echo "🎉 All integration tests passed! Implementation is complete."
    @echo "📋 Next steps:"
    @echo "   1. Start API: just run-dev"
    @echo "   2. Run performance tests: just perf-tests"
    @echo "   3. Verify 10k concurrent + <100ms p99 requirements"

# Quick test - run all non-performance tests (most common use case)
test-quick:
    @echo "🚀 Running all non-performance tests..."
    cargo test --workspace
    @echo "✅ All non-performance tests passed!"

# Minimal test - just basic functionality (good for initial development)
test-minimal:
    @echo "🔧 Running minimal test suite..."
    cargo test --test integration_test test_submit_transaction_success
    cargo test --test rate_limiting_test test_basic_rate_limiting
    @echo "✅ Minimal tests passed!"

# Complete testing workflow: start infrastructure, run tests
test-full:
    @echo "Starting databases..."
    docker-compose up -d postgres redis
    @echo "Waiting for databases to be ready..."
    sleep 5
    @echo "Running comprehensive test validation..."
    just test-validate
    @echo "Note: Performance tests require API to be running in another terminal"
    @echo "Run: just run-dev"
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