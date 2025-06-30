# Transaction Queue API - Take-Home Assignment

## Overview

This is a comprehensive take-home assignment for a Senior Rust Engineer position focused on building high-performance APIs. The task is to implement a rate-limited transaction queue API that can handle high concurrency while maintaining reliability and performance.

**Note**: This is a substantial full-stack assignment involving multiple systems (HTTP API, PostgreSQL, Redis, rate limiting, queue management). Budget 8-10 hours and feel free to focus on areas that best showcase your expertise.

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

### Quick Setup (3 steps)

1. **Clone and prepare**:
   ```bash
   git clone <repository-url>
   cd api-rate-limiting-assesment
   cp .env.example .env  # Optional: modify if needed
   ```

2. **Start infrastructure**:
   ```bash
   just up       # Starts PostgreSQL + Redis
   just migrate  # Run database migrations
   ```

3. **Run tests** (most important):
   ```bash
   just test-quick     # All integration tests (recommended)
   # or
   just test-validate  # Step-by-step with progress output
   ```

**That's it!** The mock implementation should make all tests pass.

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

The queue uses Redis for fast FIFO operations:

**Queue Implementation**:
- Redis lists provide sequential position assignment
- Each transaction gets a unique position from `RPUSH` operation
- Queue positions are globally sequential (1, 2, 3, ...)
- Priority affects processing order but positions remain unique

**Rate Limiting**:
- Default: 100 requests per minute (Premium tier)
- Per-account sliding window using Redis sorted sets
- Custom rate limits stored in `account_rate_limits` table
- Rate limit headers included in all responses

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

### Main Test Commands (Infrastructure auto-started)

```bash
# Quick validation - all integration tests (most common)
just test-quick

# Step-by-step validation with progress output
just test-validate

# All tests including performance tests
just test

# Individual test suites
just test-integration    # Core API functionality (12 tests)
just test-rate-limiting  # Rate limiting enforcement (7 tests, 1 ignored)
just test-queue         # Queue management (10 tests)
just test-edge          # Error handling (8 tests, 2 ignored)
```

### Performance Tests (Optional)

Performance tests require the API to be running:

```bash
# Terminal 1: Start API server
just run-dev

# Terminal 2: Run performance tests
just load-test        # 10k concurrent requests
just rate-limit-test  # Rate limiting under load
just perf-tests       # All performance tests
```

### Expected Results

With the implementation, you should see:
- ✅ Integration tests: 12/12 pass
- ✅ Rate limiting tests: 7/7 pass (1 ignored: long-running recovery test)
- ✅ Queue management tests: 10/10 pass
- ✅ Edge case tests: 8/8 pass (2 ignored: stress tests)
- ✅ Performance tests: Available but require API running separately

**Total: 37 core tests pass, 3 optional tests ignored**

### Troubleshooting Tests

- **Database not running**: `just up` starts PostgreSQL + Redis automatically
- **Need test output**: All commands include `--nocapture` by default
- **Performance tests failing**: Make sure API is running with `just run-dev`

## Submission Guidelines

1. **Time Limit**: Spend no more than 8-10 hours (this is a substantial take-home assignment)
2. **Focus Areas**:
   - Core functionality over polish
   - Performance over features
   - Tests for critical paths
3. **Scope Note**: This assignment covers full-stack implementation with multiple systems. Feel free to focus on the areas that best demonstrate your skills.

4. **What to Submit**:
   - Your implementation
   - Any additional tests
   - Brief notes on:
     - Design decisions
     - Trade-offs made
     - What you'd do with more time

5. **Optional Enhancements**:
dou   - Kafka integration rationale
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