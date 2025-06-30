# Transaction Queue API - Detailed Task Specification

## Background

You're building a critical component of a high-performance work queue system. This API will accept work requests (called "transactions" for this exercise), enforce rate limits, queue them for processing, and provide feedback on queue status.

**Important**: The term "transaction" here refers to any unit of work that needs to be queued - not necessarily blockchain transactions. Think of it as a generic job queue system that could handle API requests, background tasks, or any asynchronous work items.

## Technical Requirements

### 1. Rate Limiting Implementation

**Requirements:**
- Implement sliding window rate limiting
- Default: 10 requests per minute per account
- Store custom limits in `rate_limits` table
- Use Redis for tracking request counts

**Expected Behavior:**
- Check database for custom rate limit
- Fall back to default if not found
- Track requests in Redis with expiry
- Return 429 with retry-after header

**Response Headers:**
```
X-RateLimit-Limit: 10
X-RateLimit-Remaining: 7
X-RateLimit-Reset: 1704067200
```

### 2. Transaction Queue Logic

**Queue Properties:**
- FIFO with priority levels (0-4, higher = more urgent)
- Transactions processed in priority order
- Within same priority, FIFO order maintained

**Database Operations:**
1. Insert transaction with "pending" status
2. Set appropriate retry count and max retries
3. Handle unique constraint violations

**Redis Queue:**
- Maintain sorted set by priority and timestamp
- Enable fast queue position lookups
- Support estimated time calculations

### 3. Performance Optimizations

**Required Optimizations:**
- Connection pooling (already configured)
- Prepared statements via Diesel
- Redis pipelining for multiple operations
- Async/await throughout

**Bonus Optimizations:**
- Request coalescing
- Caching of rate limit configurations
- Batch inserts for high load

### 4. Error Scenarios

Handle these cases gracefully:
- Database connection failures
- Redis unavailability
- Invalid work item data
- Duplicate work item IDs
- Rate limit exhaustion

## API Specification

### Request

```http
POST /v1/transactions/submit
Content-Type: application/json

{
  "account_id": "acc_123456",
  "transaction_data": {
    "type": "data_processing",
    "payload": {"key": "value"},
    "metadata": {"source": "api"}
  },
  "priority": 2  // Optional, 0-4
}
```

### Success Response

```http
HTTP/1.1 200 OK
Content-Type: application/json

{
  "transaction_id": "550e8400-e29b-41d4-a716-446655440000",
  "queue_position": 42,
  "estimated_processing_time_seconds": 120,
  "status": "pending"
}
```

### Rate Limit Response

```http
HTTP/1.1 429 Too Many Requests
Content-Type: application/json
X-RateLimit-Limit: 10
X-RateLimit-Remaining: 0
X-RateLimit-Reset: 1704067200
Retry-After: 45

{
  "error": {
    "message": "Rate limit exceeded for account acc_123456",
    "status": 429
  }
}
```

## Implementation Notes

### State Management
The `AppState` provides:
- `db_pool`: PostgreSQL connection pool
- `redis_pool`: Redis connection pool

### Database Models
- `TransactionQueue`: Main transaction record
- `NewTransactionQueue`: For inserts
- `RateLimit`: Custom rate limit configurations

### Redis Keys
Suggested key patterns:
- Rate limiting: `rate_limit:{account_id}`
- Queue: `tx_queue:priority:{priority}`
- Queue position: `tx_position:{tx_id}`

### Estimation Algorithm
For processing time estimation:
1. Count transactions ahead in queue
2. Use average processing time (e.g., 3 seconds)
3. Consider priority levels
4. Add buffer for variance

## Testing Requirements

### Unit Tests
Test these scenarios:
- Rate limit calculation
- Queue position determination
- Error handling
- Priority ordering

### Integration Tests
- Concurrent submissions
- Rate limit enforcement
- Database transaction handling
- Redis failure scenarios

### Performance Tests
Built-in load tests to verify:
- **10k concurrent requests**: `just load-test`
  - Target: 80% success rate
  - Target: P99 < 1000ms
  - Target: >100 RPS throughput
- **Rate limiting under load**: `just rate-limit-test`
  - Verify 429 responses when limits exceeded
  - Ensure no server errors during rate limiting
- Memory usage and connection pool efficiency

## Evaluation Focus

We'll primarily evaluate:

1. **Correctness**: Does it work as specified?
2. **Performance**: Is it optimized for high load?
3. **Reliability**: How does it handle failures?
4. **Code Quality**: Is it maintainable and idiomatic?
5. **Testing**: Are edge cases covered?

## Common Pitfalls to Avoid

- Not handling Redis downtime
- Blocking operations in async context
- Forgetting indexes on database
- Race conditions in rate limiting
- Memory leaks under high load

## Bonus Points

If you finish early, consider:
- Metrics/observability
- Circuit breaker for Redis
- Batch API for multiple transactions
- WebSocket for queue updates
- Prometheus metrics endpoint

Remember: Focus on core requirements first!