# Submission Guide

## Overview

This starter repository provides a realistic foundation for implementing a high-performance, rate-limited work queue API. The codebase mirrors the architecture patterns used in production Rust services at Squads.

**Context**: This exercise uses "transaction" to mean any unit of work that needs to be queued and processed - think job queue, task processor, or async work handler. The focus is on systems design (queuing, rate limiting, performance) rather than specific work types.

## What's Provided

### ✅ Infrastructure Setup
- **Rust workspace** with shared dependencies
- **PostgreSQL** with diesel-async and bb8 connection pooling
- **Redis** with deadpool for rate limiting and queue management
- **Axum** web framework with extractors and error handling
- **Docker** setup for easy development environment
- **Database migrations** with proper indexing

### ✅ Code Structure
- **Shared libraries** (`postgres_models`, `redis_cache`)
- **API service** with modular routing
- **Database models** with async support
- **Redis utilities** for rate limiting and queues
- **Error handling** with automatic JSON responses
- **Development tools** (justfile, tests)

## Your Task

Implement the `submit` handler in `services/api/src/v1/transactions/submit.rs`.

The file contains:
- Complete request/response types
- Handler function signature
- Detailed TODO comments for each requirement
- Example patterns for database and Redis operations

### Core Requirements

1. **Rate Limiting**: Enforce per-account limits using Redis
2. **Queue Management**: Persist to PostgreSQL, track in Redis
3. **Performance**: Handle 10k+ concurrent requests
4. **Error Handling**: Graceful failure modes

## Getting Started

```bash
# Copy environment file
cp .env.example .env

# Start development environment
docker-compose up -d

# Run the API
just run

# Or run with explicit environment
just run-dev
```

## Testing Your Implementation

```bash
# Basic functionality test
curl -X POST http://localhost:3000/v1/transactions/submit \
  -H "Content-Type: application/json" \
  -d '{"account_id":"test-123","transaction_data":{"type":"data_processing","payload":{"key":"value"}}}'

# Rate limit test (run multiple times quickly)
for i in {1..15}; do
  curl -X POST http://localhost:3000/v1/transactions/submit \
    -H "Content-Type: application/json" \
    -d '{"account_id":"test-123","transaction_data":{"type":"test_work"}}' &
done

# Built-in load tests
just load-test          # 10k concurrent requests
just rate-limit-test    # Rate limiting under load
just perf-tests         # All performance tests
```

## Evaluation Criteria

### 🎯 Primary Focus
- **Correctness**: Does it work as specified?
- **Performance**: Can it handle high load efficiently?
- **Code Quality**: Is it clean, idiomatic Rust?

### 🏆 Bonus Points
- Comprehensive error handling
- Observable metrics/logging  
- Thoughtful edge case handling
- Performance optimizations
- Good test coverage

## Submission

Submit your implementation with:

1. **Your code** (focus on `submit.rs`)
2. **Brief notes** (2-3 paragraphs) covering:
   - Key design decisions
   - Trade-offs you made
   - What you'd improve with more time
3. **Any additional tests** you wrote

## Tips for Success

- **Start simple**: Get basic functionality working first
- **Use the provided utilities**: `RateLimiter`, `QueueManager`, error types
- **Follow the patterns**: Look at existing code structure
- **Test early**: Verify with curl/manual testing
- **Performance matters**: Think about database queries and Redis operations

## Example Usage Patterns

### Database Operations
```rust
use diesel::prelude::*;
use diesel_async::RunQueryDsl;

let transaction = NewTransactionQueue::new(account_id, data);
let result = diesel::insert_into(transaction_queue::table)
    .values(&transaction)
    .get_result::<TransactionQueue>(&mut db_conn)
    .await?;
```

### Rate Limiting
```rust
let rate_limiter = RateLimiter::new(state.redis_pool.clone());
let rate_result = rate_limiter
    .check_rate_limit(&account_id, 10, 60)
    .await?;

if !rate_result.allowed {
    return Err(AppError::too_many_requests("Rate limit exceeded"));
}
```

Good luck! Focus on demonstrating your ability to build reliable, high-performance APIs in Rust.