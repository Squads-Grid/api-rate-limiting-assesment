# List available commands
default:
    @just --list

# === Development Setup ===

# Start infrastructure (PostgreSQL + Redis)
up:
    docker-compose up -d

# Run database migrations
migrate:
    diesel migration run --migration-dir db/migrations

# Stop infrastructure
down:
    docker-compose down

# === Running the API ===

# Run the API server
run:
    cargo run --bin api

# Run with development environment variables
run-dev:
    DATABASE_URL=postgres://postgres:postgres@localhost:5432/transaction_queue \
    REDIS_URL=redis://localhost:6379 \
    RUST_LOG=transaction_queue_api=debug,tower_http=debug \
    cargo run --bin api

# === Testing ===

# Quick test - run all non-performance tests (most common)
test-quick:
    @echo "🚀 Running all non-performance tests..."
    cargo test --workspace
    @echo "✅ All non-performance tests passed!"

# Step-by-step validation with progress output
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

# Run all tests including performance tests
test:
    cargo test --workspace -- --include-ignored

# Individual test suites
test-integration:
    cargo test --test integration_test

test-rate-limiting:
    cargo test --test rate_limiting_test

test-queue:
    cargo test --test queue_management_test

test-edge:
    cargo test --test edge_cases_test

# === Performance Tests (require API running) ===

# 10k concurrent request test
load-test:
    cargo test --test load_test --release -- test_10k_concurrent_requests --ignored --nocapture

# Rate limiting under load test
rate-limit-test:
    cargo test --test load_test --release -- test_rate_limit_under_load --ignored --nocapture

# All performance tests
perf-tests: load-test rate-limit-test

# === Code Quality ===

# Format code
fmt:
    cargo fmt --all

# Run clippy linter
clippy:
    cargo clippy --all-targets --all-features -- -D warnings

# Run CI checks (format, lint, test)
ci: fmt clippy test-quick