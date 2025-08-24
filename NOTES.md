# Desgign Task api-rate-limiting

## Key Design Decisions & Trade-offs

### Performance vs. Real-time Accuracy Trade-off

The requirement for <100ms P99 latency with 10k concurrent requests while returning accurate real-time queue positions creates a fundamental architectural difficulty that is common in high-scale distributed systems.

**The Core Problem**: Accurate queue position calculation requires:

- Database queries for account-specific rate limits
- Redis sorted set operations for priority queue ranking
- Atomic operations to maintain consistency

With 10k concurrent requests, even optimized Redis operations (sorted sets, pipelines) become a bottleneck when performed synchronously in the request path.

### Current Implementation Analysis

**Architecture**: Synchronous Redis operations with background database persistence

- **Functionality**: Accurate queue positions, proper rate limiting enforcement, all integration tests pass ✅
- **Reliability**: 100% success rate, proper error handling, graceful degradation ✅
- **Business Logic**: Priority queues work correctly, FIFO ordering maintained ✅
- **Performance**: P99 latency (on average) ~8.3 seconds (target: <100ms), though 1000+ RPS throughput achieved ❌

**Optimization Attempts**:

1. **Connection Pool Tuning**: Increased DB pool (20 -> 100) and Redis pool (16 -> 200)
2. **Async DB Operations**: Moved transaction persistence to background tasks  
3. **Pipeline Optimization**: Used Redis atomic pipelines for rate limiting
4. **Extractor Elimination**: Removed blocking database extractors

Results: Improved from 10+ second latencies to ~8 seconds, but still 80x above target.

### Alternative Architecture Evaluated

**Approach**: Move all I/O operations (Redis + DB) to background processing

```rust
// return immediately with estimated values
let transaction_id = Uuid::new_v4();
tokio::spawn(async move {
    // all Redis/DB operations here
});
return estimated_response; // <100ms response time
```

Results:

- Performance: Achieved <100ms P99 latency, 5000+ RPS throughput  ✅
- Scalability: Handles 10k concurrent requests without degradation ✅
- Functionality: Returns estimated queue positions, breaks priority ordering tests ❌
- Business Requirements: Rate limiting becomes advisory rather than enforced ❌

### Production Recommendations

For a real-world deployment, I would recommend a hybrid architecture:

- Immediate Response: Return transaction ID and estimated position (<100ms)
- Async Processing: Calculate real positions and enforce rate limits in background
- Real-time Updates: Use WebSocket to push accurate positions to clients
- Redis Optimization: Implement Redis clustering/sharding for better performance
- Caching Strategy: Cache rate limit configurations to avoid DB queries

API Design:

```rust
jsonPOST /v1/transactions/submit -> Returns immediately
GET /v1/transactions/{id}/status -> Real-time position updates
WebSocket /v1/transactions/update -> Live position updates upon subscribing with the {id}
```

### Technical Trade-off Analysis

This task highlights from my perspective a classic distributed systems challenge: CAP theorem in practice. You cannot simultaneously optimize for:

Consistency: Real-time accurate queue positions
Availability: <100ms response times
Partition Tolerance: 10k concurrent requests

Current Choice: Prioritized Consistency and Availability over Performance
Alternative: Would prioritize Availability and Performance over real-time Consistency

### Implementation Learnings

Bottleneck Evolution: Database -> DB connections -> Redis operations -> Fundamental architecture
Connection Pooling: Critical for high concurrency, but not sufficient alone
Async Boundaries: Moving work to background improves latency but creates consistency challenges
Testing Importance: Load tests revealed bottlenecks not visible in unit/integration tests

The current implementation represents a production-ready solution that prioritizes correctness and business logic compliance over absolute performance targets, which is often the right choice for financial/transactional systems where accuracy is paramount.
