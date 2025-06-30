# Transaction Queue API - Take-Home Assignment

## Overview

This is a take-home assignment for a Senior Rust Engineer position focused on building high-performance APIs. The task is to implement a rate-limited transaction queue API that can handle high concurrency while maintaining reliability and performance.

## User Story & Business Context

**Scenario**: You're building the backend for a Solana program that handles account creation for various DeFi protocols and applications. While Solana itself handles transaction prioritization, your program has a critical constraint: it can only safely process **20 account creations per block** (400ms intervals) due to program-specific limitations.

**The Problem**: 
- DeFi protocols, wallets, and dApps submit account creation requests via API
- Demand often exceeds the 20 accounts/block capacity (3,000 accounts/minute theoretical max)
- Different clients have different SLAs based on their service tier and business requirements
- Fair queuing is essential to prevent high-volume clients from monopolizing the limited capacity

**The Constraint**:
```
Solana Block Time: 400ms
Program Capacity: 20 account creations per block
Theoretical Max: 3,000 accounts/minute
Reality: Need fair queuing + rate limiting for SLA management
```

**What You're Building**:
```
Account Creation Request → Rate Check → Queue Position → Solana Program Call
     ↓                     ↓            ↓               ↓
"Create PDA for user"    "100/min SLA"  "Position #7"   "Next block slot"
```

**Real-World Examples**:
- **Enterprise DeFi Protocol**: "Create 50 user PDAs for new feature launch" (Enterprise Tier: 500/min, priority: high)
- **Premium Wallet Provider**: "Create account for new user onboarding" (Premium Tier: 100/min, priority: medium)  
- **Basic Gaming dApp**: "Create player inventory accounts" (Basic Tier: 20/min, priority: low)
- **Enterprise Exchange**: "Bulk create accounts for institutional users" (Enterprise Tier: 500/min, priority: critical)

**Why This Matters**: Your queue API must efficiently allocate the scarce resource (20 accounts/block) across multiple clients while respecting their SLAs and preventing any single client from starving others.

**Technical Context**: "Transactions" in this exercise refers to Solana account creation requests - each containing account metadata, program parameters, and SLA requirements. This is a systems design exercise focusing on resource allocation, rate limiting, and SLA management rather than the actual Solana program logic.

## System Architecture

```
┌─────────────────┐    HTTP    ┌─────────────────┐
│    Client       │ ────────→  │   Axum API      │
│  (10k+ conc)    │  POST      │   (Rust)        │
└─────────────────┘  /submit   └─────────────────┘
                                        │
                                        ▼
                               ┌─────────────────┐
                               │  Rate Limiter   │
                               │    (Redis)      │
                               │  10 req/min     │
                               └─────────────────┘
                                        │
                                        ▼
                     ┌─────────────────┐│┌─────────────────┐
                     │  Queue Manager  │││   PostgreSQL    │
                     │    (Redis)      │││   (Persist)     │
                     │  FIFO+Priority  │││  Transactions   │
                     └─────────────────┘│└─────────────────┘
                                        ▼
                               ┌─────────────────┐
                               │    Response     │
                               │ Queue Position  │
                               │ + Rate Headers  │
                               └─────────────────┘
```

**Key Components:**
- **Axum API**: HTTP server handling concurrent requests
- **Redis**: Fast rate limiting & queue position tracking  
- **PostgreSQL**: Persistent transaction storage
- **Rate Limiter**: Per-account sliding window limits
- **Queue Manager**: FIFO with priority support

## Task Requirements

### Core Functionality

Implement the transaction submission endpoint (`POST /v1/transactions/submit`) with the following features:

**Example API Call**:
```json
POST /v1/transactions/submit
{
  "account_id": "defi_protocol_premium_001", 
  "transaction_data": {
    "account_type": "user_pda",
    "owner_pubkey": "7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
    "seed": "user_vault_12345",
    "program_id": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
    "space_bytes": 165,
    "lamports": 2039280
  },
  "priority": 7
}
```

**Example Response**:
```json
{
  "transaction_id": "550e8400-e29b-41d4-a716-446655440000",
  "queue_position": 23,
  "estimated_processing_time_seconds": 69,
  "status": "pending"
}
```

1. **Rate Limiting** (per account tier)
   - **Basic Tier**: 20 account creations per minute 
   - **Premium Tier**: 100 account creations per minute
   - **Enterprise Tier**: 500 account creations per minute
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

### Queue Position Calculation Logic

The queue position algorithm should consider priority levels:

1. **High Priority (priority > 5)**: Front third of queue
2. **Medium Priority (priority 1-5)**: Middle section of queue  
3. **Low/No Priority (priority ≤ 0)**: End of queue

**Redis Queue Operations**:
- Use Redis lists for fast FIFO operations
- Track queue length with `LLEN queue_name`
- Enqueue with `LPUSH` for priority or `RPUSH` for regular
- Calculate position based on priority and current queue state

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
    request.transaction_data, // e.g. {"job_type": "pdf_conversion", "file_size": 50000000, "pages": 100}
);

let inserted = diesel::insert_into(transaction_queue::table)
    .values(&transaction)
    .get_result::<TransactionQueue>(&mut db_conn)
    .await?;

// Queue position calculation
let queue_manager = QueueManager::new(state.redis_pool.clone());
let queue_length = queue_manager.queue_length("transaction_queue").await?;

let queue_position = match transaction.priority {
    p if p > 5 => (queue_length / 3).max(1),    // High priority
    p if p > 0 => (queue_length / 2).max(1),    // Medium priority  
    _ => queue_length,                           // Low/no priority
};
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

#### Option 1: Built-in Performance Tests (Recommended)
```bash
# Start API server first (separate terminal)
just run-dev

# Then run performance tests
just load-test        # 10k concurrent request test
just rate-limit-test  # Rate limiting under load test
just perf-tests       # All performance tests
```

#### Option 2: Simple Performance Validation (Alternative)
If you're having issues with the full load tests, you can validate basic performance:
```bash
# Quick concurrent test (1000 requests)
cargo test test_basic_concurrent_performance --test load_test --release -- --ignored

# Manual validation with curl (check response times)
time curl -X POST http://localhost:3000/v1/transactions/submit \
  -H "Content-Type: application/json" \
  -d '{
    "account_id": "defi_protocol_test", 
    "transaction_data": {
      "account_type": "token_account",
      "owner_pubkey": "7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
      "seed": "test_vault_001",
      "program_id": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",
      "space_bytes": 165,
      "lamports": 2039280
    },
    "priority": 3
  }'
```

#### Option 3: External Load Testing Tools
```bash
# Install hey (HTTP load testing tool)
# brew install hey  # macOS
# apt-get install hey  # Ubuntu

# Run external load test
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