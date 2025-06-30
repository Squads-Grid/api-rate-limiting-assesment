# Transaction Queue API - Take-Home Assignment

## Overview

This is a take-home assignment for a Senior Rust Engineer position focused on building high-performance APIs. The task is to implement a rate-limited transaction queue API that can handle high concurrency while maintaining reliability and performance.

**Note**: "Transactions" in this context refers to abstract units of work that need to be queued and processed - think API requests, background jobs, or any asynchronous work items. This is a systems design exercise focusing on queuing, rate limiting, and performance rather than specific transaction types.

## Task Requirements

### Core Functionality

Implement the transaction submission endpoint (`POST /v1/transactions/submit`) with the following features:

1. **Rate Limiting** (per account)
   - Default: 10 transactions per minute per account
   - Configurable limits per account in the database
   - Return appropriate 429 status when limit exceeded
   - Include rate limit headers in response

2. **Queue Management**
   - FIFO queue with priority support
   - Persist transactions to PostgreSQL
   - Use Redis for queue position tracking
   - Return queue position and estimated time

3. **Performance Requirements**
   - Handle 10,000+ concurrent requests
   - Sub-100ms response time at p99
   - Efficient database queries
   - Proper connection pooling

4. **Error Handling**
   - Graceful degradation under load
   - Retry logic for transient failures
   - Comprehensive error responses
   - Circuit breaker pattern (bonus)

### Evaluation Criteria

- **Code Quality**: Clean, idiomatic Rust code
- **Architecture**: Scalable design decisions
- **Performance**: Efficient implementation
- **Testing**: Comprehensive test coverage
- **Documentation**: Clear code and API documentation

## Getting Started

### Prerequisites

- Rust 1.83+
- Docker & Docker Compose
- PostgreSQL and Redis (provided via docker-compose)
- PostgreSQL client (for manual DB inspection, optional)
- Redis client (for manual Redis inspection, optional)

### Setup

1. Clone the repository
2. Copy `.env.example` to `.env`
3. Run with Docker Compose:
   ```bash
   docker-compose up
   ```

### Local Development

Without Docker:
```bash
# Start PostgreSQL and Redis
# Update .env with connection strings

# Run migrations
diesel migration run

# Run the server
cargo run --bin api
```

### Project Structure

```
├── libs/
│   ├── postgres_models/    # Database models and schema
│   └── redis_cache/        # Redis utilities and rate limiter
├── services/
│   └── api/               # API service
│       └── src/
│           ├── v1/        # API v1 endpoints
│           │   └── transactions/
│           │       └── submit.rs  # YOUR IMPLEMENTATION HERE
│           ├── extractors/  # Axum extractors
│           └── errors.rs    # Error handling
└── db/
    └── migrations/        # Database migrations
```

## Implementation Guide

The main task is to implement `services/api/src/v1/transactions/submit.rs`. The file contains:
- Request/Response types
- Handler signature
- TODO comments for each requirement

### Key Components Available

1. **Database Connection** 
   - Use `DatabaseConnection` extractor
   - Async queries with diesel-async
   - Models in `postgres_models`

2. **Redis Utilities**
   - `RateLimiter` for rate limiting
   - `QueueManager` for queue operations
   - Connection via `AppState`

3. **Error Handling**
   - `AppError` type with HTTP status
   - Automatic error conversion
   - JSON error responses

### Example Implementation Pattern

```rust
// Check rate limit
let rate_limiter = RateLimiter::new(state.redis_pool.clone());
let rate_result = rate_limiter
    .check_rate_limit(&request.account_id, 10, 60)
    .await?;

if !rate_result.allowed {
    return Err(AppError::too_many_requests("Rate limit exceeded"));
}

// Database operation
use diesel::prelude::*;
use diesel_async::RunQueryDsl;

let transaction = NewTransactionQueue::new(
    request.account_id,
    request.transaction_data,
);

let inserted = diesel::insert_into(transaction_queue::table)
    .values(&transaction)
    .get_result::<TransactionQueue>(&mut db_conn)
    .await?;
```

## Testing

**Important**: All tests require PostgreSQL and Redis to be running. Start them first:
```bash
docker-compose up -d
```

### Unit Tests
```bash
cargo test
```

### Integration Tests
```bash
cargo test --test integration
```

### Load Testing
```bash
# Built-in 10k concurrent request test
just load-test

# Rate limiting under load test
just rate-limit-test

# All performance tests
just perf-tests

# Alternative with hey (external tool)
just load-test-hey
```

## Submission Guidelines

1. **Time Limit**: Spend no more than 4-6 hours
2. **Focus Areas**: 
   - Core functionality over polish
   - Performance over features
   - Tests for critical paths

3. **What to Submit**:
   - Your implementation
   - Any additional tests
   - Brief notes on:
     - Design decisions
     - Trade-offs made
     - What you'd do with more time

4. **Optional Enhancements**:
   - Kafka integration rationale
   - Observability (metrics/tracing)
   - Advanced queue algorithms
   - Batch processing

## Resources

- [Axum Documentation](https://docs.rs/axum/latest/axum/)
- [Diesel Async Guide](https://github.com/weiznich/diesel_async)
- [Redis Commands](https://redis.io/commands)
- [bb8 Connection Pool](https://docs.rs/bb8/latest/bb8/)

## Questions?

If you have questions about the requirements, make reasonable assumptions and document them in your submission notes.

Good luck!