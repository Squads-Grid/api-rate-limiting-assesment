# Test Suite Documentation

This comprehensive test suite serves as the **primary metric for task completeness** for the transaction queue API take-home assignment. All tests must pass for the implementation to be considered complete.

## Test Categories

### 1. Integration Tests (`integration_test.rs`)
**Purpose**: Validate core API functionality and business logic

**Key Tests**:
- `test_submit_transaction_success` - Basic transaction submission
- `test_submit_transaction_with_priority` - Priority handling
- `test_submit_transaction_invalid_account_id` - Input validation
- `test_sequential_queue_positions` - Queue ordering
- `test_concurrent_submissions` - Race condition handling
- `test_response_format` - API contract compliance

**Success Criteria**: All tests pass, demonstrating basic functionality works correctly.

### 2. Rate Limiting Tests (`rate_limiting_test.rs`)
**Purpose**: Validate rate limiting implementation per account

**Key Tests**:
- `test_basic_rate_limiting` - Default 10/minute limit enforcement
- `test_exact_rate_limit_enforcement` - Precise limit boundaries
- `test_per_account_rate_limiting` - Account isolation
- `test_rate_limit_headers` - Proper HTTP headers
- `test_concurrent_rate_limiting` - Concurrency doesn't bypass limits
- `test_rate_limit_recovery` - Time window reset (ignored by default)

**Success Criteria**: Rate limiting works as specified (10 requests/minute per account) with proper HTTP responses and headers.

### 3. Queue Management Tests (`queue_management_test.rs`)
**Purpose**: Validate queue operations, positioning, and priority handling

**Key Tests**:
- `test_basic_queue_position` - Position assignment
- `test_unique_sequential_positions` - No duplicate positions
- `test_priority_queue_ordering` - Priority affects processing order
- `test_multi_account_queue_isolation` - Account separation
- `test_estimated_processing_time` - Time calculation logic
- `test_concurrent_queue_consistency` - Thread safety

**Success Criteria**: Queue behaves as FIFO with priority support, all positions are unique and properly calculated.

### 4. Performance/Load Tests (`load_test.rs`)
**Purpose**: Validate performance requirements (10k concurrent, <100ms p99)

**Key Tests**:
- `test_10k_concurrent_requests` - **PRIMARY REQUIREMENT TEST**
- `test_rate_limit_under_load` - Rate limiting under stress
- `test_sustained_load` - Long-running stability (ignored)
- `test_memory_stability` - Memory leak detection (ignored)
- `test_large_payload_performance` - Large data handling (ignored)
- `test_mixed_workload_performance` - Real-world simulation (ignored)

**Success Criteria**: 
- ✅ **CRITICAL**: Handle 10,000 concurrent requests
- ✅ **CRITICAL**: Sub-100ms p99 response time
- ✅ **CRITICAL**: 99%+ success rate
- ✅ **CRITICAL**: >100 RPS throughput

### 5. Edge Cases & Error Handling (`edge_cases_test.rs`)
**Purpose**: Validate system robustness and error handling

**Key Tests**:
- `test_extremely_large_payload` - 10MB payload handling
- `test_malformed_json_edge_cases` - Invalid input handling
- `test_special_character_account_ids` - Unicode/special chars
- `test_extreme_priority_values` - Boundary value testing
- `test_deeply_nested_transaction_data` - Complex JSON structures
- `test_duplicate_concurrent_requests` - Idempotency
- `test_null_undefined_values` - Null value handling

**Success Criteria**: System handles edge cases gracefully without crashes, returns appropriate error codes.

## Running the Tests

### Prerequisites
```bash
# Start infrastructure
just up  # or: docker-compose up -d

# Run migrations
just migrate

# Start API server (in separate terminal)
just run-dev
```

### Test Execution

#### Run All Basic Tests
```bash
# Standard integration tests
cargo test --test integration_test
cargo test --test rate_limiting_test  
cargo test --test queue_management_test
cargo test --test edge_cases_test
```

#### Run Performance Tests
```bash
# Critical performance tests (requires API running)
cargo test load_test --release -- --ignored --nocapture
cargo test rate_limit_load_test --release -- --ignored --nocapture

# All performance tests
just perf-tests
```

#### Run Specific Test Categories
```bash
# Just the main 10k load test
cargo test test_10k_concurrent_requests --release -- --ignored --nocapture

# Rate limiting validation
cargo test test_basic_rate_limiting --exact

# Queue management validation  
cargo test test_priority_queue_ordering --exact
```

### Test Environment Validation

The test suite automatically validates the environment:
- API server is running on localhost:3000
- PostgreSQL database is accessible
- Redis cache is accessible
- All services respond to health checks

## Success Metrics

### Minimum Passing Criteria (Implementation Complete)

1. **All Integration Tests Pass** (100%)
   - Basic functionality working
   - Input validation correct
   - Response format compliant

2. **All Rate Limiting Tests Pass** (100%)
   - 10/minute limit enforced
   - Per-account isolation
   - Proper HTTP responses

3. **All Queue Management Tests Pass** (100%)
   - FIFO queue with priority
   - Unique position assignment
   - Concurrent safety

4. **Core Performance Tests Pass** (100%)
   - 10k concurrent request test
   - Rate limiting under load test

### Stretch Goals (Exceptional Implementation)

5. **Extended Performance Tests Pass** (Optional)
   - Sustained load tests
   - Memory stability tests
   - Mixed workload tests

6. **Edge Case Handling** (90%+)
   - Graceful error handling
   - Input validation edge cases
   - System resilience tests

## Test Output Interpretation

### Success Indicators
- ✅ All assertions pass
- ✅ Performance metrics meet requirements
- ✅ No test timeouts or crashes
- ✅ Consistent results across multiple runs

### Warning Signs
- ⚠️ Intermittent failures
- ⚠️ Performance metrics close to limits
- ⚠️ High memory usage during tests
- ⚠️ Database connection issues

### Failure Modes
- ❌ Assertion failures (logic errors)
- ❌ Test timeouts (performance issues)
- ❌ Connection errors (infrastructure problems)
- ❌ Rate limiting not working (Redis issues)

## Common Issues & Solutions

### Test Failures

**Rate Limiting Not Working**
```bash
# Check Redis is running
docker-compose ps redis

# Check Redis logs
docker-compose logs redis
```

**Database Errors**
```bash
# Check PostgreSQL is running
docker-compose ps postgres

# Run migrations
just migrate

# Reset database if needed
just db-reset
```

**API Not Responding**
```bash
# Check API is running
curl http://localhost:3000/health

# Start API server
just run-dev
```

**Performance Test Failures**
- Ensure no other load on system
- Run with `--release` flag for optimized builds
- Check system resources (CPU, memory)
- Verify database/Redis performance

### Environment Issues

**Port Conflicts**
- API: localhost:3000
- PostgreSQL: localhost:5432  
- Redis: localhost:6379

**Resource Constraints**
- Minimum 4GB RAM recommended for load tests
- SSD storage for database performance
- Modern CPU for concurrent processing

## Test Development Guidelines

### Adding New Tests
1. Follow existing patterns in test modules
2. Use `TestClient` helper utilities
3. Generate unique account IDs to avoid conflicts
4. Include both positive and negative test cases
5. Add performance assertions where relevant

### Test Data Management
- Use `TestData::unique_account_id()` for isolation
- Use `TestData::sample_transaction_data()` for consistency
- Avoid hardcoded values that may conflict
- Clean up test data automatically

### Performance Testing
- Always use `#[ignore]` for slow tests
- Include timeout handling for requests
- Measure and assert performance metrics
- Test with realistic data volumes

## Continuous Integration

### Automated Test Pipeline
```bash
# Fast feedback loop
just ci  # fmt + clippy + unit tests

# Full validation (requires infrastructure)
just test-full  # includes integration tests

# Performance validation (manual)
just perf-tests  # requires API running
```

### Test Reliability
- Tests are designed to be deterministic
- Proper cleanup between test runs
- Environment validation before execution
- Retry logic for transient failures

This test suite provides comprehensive validation that the transaction queue API implementation meets all requirements and handles edge cases appropriately.