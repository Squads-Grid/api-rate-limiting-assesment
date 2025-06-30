# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust-based high-performance transaction queue API designed to handle 10,000+ concurrent requests with sub-100ms p99 response times. It implements rate limiting, queue management, and transaction processing using Axum, PostgreSQL, and Redis.

## Essential Commands

### Development Workflow
```bash
# Start infrastructure (PostgreSQL + Redis)
just up  # or: docker-compose up -d postgres redis

# Run database migrations
just migrate  # or: diesel migration run

# Run the API server with environment variables
just run-dev  # includes DATABASE_URL, REDIS_URL, and RUST_LOG

# Run in another terminal
just run  # or: cargo run --bin api
```

### Testing Commands
```bash
# Run all tests (requires DB/Redis running)
just test  # or: cargo test --workspace

# Run specific test suites
cargo test --test integration_test      # Core functionality
cargo test --test rate_limiting_test    # Rate limiting validation
cargo test --test queue_management_test # Queue operations
cargo test --test edge_cases_test       # Error handling

# Performance tests (requires API running in another terminal)
just load-test        # 10k concurrent request test (CRITICAL)
just rate-limit-test  # Rate limiting under load
just perf-tests       # All performance tests

# Run a single test
cargo test test_name -- --exact

# Test with output
cargo test test_name -- --nocapture
```

### Code Quality
```bash
# Format code
just fmt  # or: cargo fmt --all

# Run linter (warnings as errors)
just clippy  # or: cargo clippy --all-targets --all-features -- -D warnings

# Full CI checks (fmt + clippy + test)
just ci
```

### Database Operations
```bash
# Reset database
just db-reset  # or: diesel database reset

# Generate schema after migration changes
just schema  # Updates libs/postgres_models/src/schema.rs
```

## Architecture

### Workspace Structure
- **libs/postgres_models**: Database models, schema definitions, and diesel types
- **libs/redis_cache**: Redis connection pool, rate limiter, and queue manager implementations
- **services/api**: Main HTTP API service using Axum framework

### Key Design Patterns
1. **Extractors**: Custom Axum extractors in `services/api/src/extractors/` for database connections and request validation
2. **Error Handling**: Centralized error types in `services/api/src/errors.rs` with automatic HTTP status mapping
3. **Connection Pooling**: bb8 for PostgreSQL, deadpool-redis for Redis
4. **Async Everything**: Uses tokio runtime with diesel-async for non-blocking database operations

### Critical Implementation Details

#### Rate Limiting
- Implemented in `libs/redis_cache/src/rate_limiter.rs`
- Uses Redis sliding window algorithm
- Per-account configurable limits stored in `account_rate_limits` table
- Default: 100 requests per minute (Premium tier)

#### Queue Management
- Queue positions tracked in Redis for fast lookups
- Transactions persisted to PostgreSQL `transaction_queue` table
- FIFO with priority support (higher priority = processed first)
- Status tracking: pending → processing → completed/failed

#### Performance Considerations
- Connection pooling configured for high concurrency
- Prepared statements for repeated queries
- Redis for hot data (rate limits, queue positions)
- PostgreSQL for persistence and complex queries

### Database Schema
Key tables:
- `accounts`: Account information and metadata
- `account_rate_limits`: Custom rate limits per account
- `transaction_queue`: Main queue table with status, priority, timestamps
- `transaction_logs`: Audit trail of all transactions

### Testing Strategy
1. **Unit Tests**: Test individual components in isolation
2. **Integration Tests**: Test API endpoints with real DB/Redis (17 tests)
3. **Rate Limiting Tests**: Validate per-account limits and headers (8 tests)
4. **Queue Management Tests**: FIFO, priority, concurrent safety (10 tests)
5. **Performance Tests**: 10k concurrent, <100ms p99, throughput (6 tests)
6. **Edge Case Tests**: Error handling, malformed input, resilience (8 tests)

**Total**: 49 comprehensive tests covering all requirements

## Common Development Tasks

### Adding a New Endpoint
1. Create handler in `services/api/src/v1/` following existing patterns
2. Define request/response types with serde derives
3. Add route in `services/api/src/main.rs` router configuration
4. Write integration test in `services/api/tests/integration/`

### Modifying Database Schema
1. Create migration: `diesel migration generate migration_name`
2. Write up.sql and down.sql
3. Run migration: `just migrate`
4. Regenerate schema: `just schema`
5. Update models in `libs/postgres_models/src/models.rs`

### Debugging Performance
1. Enable debug logging: `RUST_LOG=transaction_queue_api=debug,tower_http=debug`
2. Monitor connection pool metrics in logs
3. Use Redis MONITOR command to watch Redis operations
4. Check PostgreSQL slow query log

## Test Suite as Completion Metric

The comprehensive test suite serves as the **primary metric for task completeness**. Implementation is considered complete when:

### Critical Tests (Must Pass 100%)
1. **Integration Tests**: All basic functionality tests pass
2. **Rate Limiting Tests**: 100/minute per account enforcement (Premium tier)
3. **Queue Management Tests**: FIFO with priority, unique positions
4. **Performance Tests**: 10k concurrent, <100ms p99, 99% success rate

### Test Categories
- `integration_test.rs` - Core API functionality (17 tests)
- `rate_limiting_test.rs` - Rate limiting enforcement (8 tests)
- `queue_management_test.rs` - Queue operations (10 tests)
- `load_test.rs` - Performance requirements (6 tests, some ignored)
- `edge_cases_test.rs` - Error handling robustness (8 tests)

### Running the Full Test Suite
```bash
# 1. Start infrastructure
just up

# 2. Run migrations
just migrate

# 3. Start API (separate terminal)
just run-dev

# 4. Run all integration tests
cargo test --test integration_test
cargo test --test rate_limiting_test
cargo test --test queue_management_test
cargo test --test edge_cases_test

# 5. Run critical performance tests
cargo test test_10k_concurrent_requests --release -- --ignored --nocapture
cargo test test_rate_limit_under_load --release -- --ignored --nocapture
```

### Test Documentation
See `services/api/tests/README.md` for detailed test documentation, success criteria, and troubleshooting.

## Important Notes

- **Tests are the completion metric** - implementation is done when tests pass
- Always run `just ci` before committing to ensure code quality
- Tests require PostgreSQL and Redis to be running (`just up`)
- Load tests require the API to be running in a separate terminal
- The main implementation task is in `services/api/src/v1/transactions/submit.rs`
- Rate limit headers must be included in all responses (X-RateLimit-*)
- Queue position calculation should consider priority ordering
- Performance tests use `#[ignore]` attribute - run manually with `--ignored`