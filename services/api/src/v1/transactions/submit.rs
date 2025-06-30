use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;

use crate::{
    errors::{AppError, AppResult},
    extractors::DatabaseConnection,
    lib::AppState,
};
use postgres_models::{
    models::transaction_queue::{NewTransactionQueue, TransactionQueue},
    models::rate_limits::RateLimit,
    schema::{transaction_queue, rate_limits},
};
use redis_cache::{RateLimiter, QueueManager};

#[derive(Debug, Deserialize)]
pub struct SubmitTransactionRequest {
    pub account_id: String,
    pub transaction_data: serde_json::Value,
    pub priority: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct SubmitTransactionResponse {
    pub transaction_id: Uuid,
    pub queue_position: i64,
    pub estimated_processing_time_seconds: i64,
    pub status: String,
}

/// Submit a Solana account creation request to the queue
pub async fn handler(
    State(state): State<AppState>,
    DatabaseConnection(mut db_conn): DatabaseConnection,
    Json(request): Json<SubmitTransactionRequest>,
) -> AppResult<impl IntoResponse> {
    // Step 1: Validate input
    if request.account_id.is_empty() {
        return Err(AppError::bad_request("account_id cannot be empty"));
    }
    
    // Step 2: Check custom rate limits for this account (if any)
    let custom_rate_limit = rate_limits::table
        .filter(rate_limits::account_id.eq(&request.account_id))
        .filter(rate_limits::limit_type.eq("transaction_submit"))
        .first::<RateLimit>(&mut db_conn)
        .await
        .optional()?;
    
    let (max_requests, window_seconds) = if let Some(limit) = custom_rate_limit {
        (limit.max_requests as u32, limit.window_seconds as u64)
    } else {
        (100, 60) // Default: 100 account creations per minute (Premium tier)
    };
    
    // Step 3: Check rate limit using Redis
    let rate_limiter = RateLimiter::new(state.redis_pool.clone());
    let rate_result = rate_limiter
        .check_rate_limit(&request.account_id, max_requests, window_seconds)
        .await?;
    
    // Prepare rate limit headers
    let mut headers = HeaderMap::new();
    headers.insert("x-ratelimit-limit", max_requests.to_string().parse().unwrap());
    headers.insert("x-ratelimit-remaining", rate_result.remaining.to_string().parse().unwrap());
    headers.insert("x-ratelimit-reset", rate_result.reset_at.to_string().parse().unwrap());
    
    if !rate_result.allowed {
        let error_json = Json(serde_json::json!({
            "error": {
                "message": "Rate limit exceeded",
                "status": 429
            }
        }));
        return Ok((StatusCode::TOO_MANY_REQUESTS, headers, error_json).into_response());
    }
    
    // Step 4: Create account creation request in database
    let mut new_transaction = NewTransactionQueue::new(
        request.account_id.clone(),
        request.transaction_data.clone(),
    );
    
    // Set priority if provided
    if let Some(priority) = request.priority {
        new_transaction.priority = priority;
    }
    
    let transaction = diesel::insert_into(transaction_queue::table)
        .values(&new_transaction)
        .get_result::<TransactionQueue>(&mut db_conn)
        .await?;
    
    // Step 5: Add to Redis queue and calculate position based on Solana constraints
    let queue_manager = QueueManager::new(state.redis_pool.clone());
    let queue_name = "transaction_queue";
    
    // Enqueue the transaction
    let _ = queue_manager
        .enqueue(queue_name, &transaction.id.to_string())
        .await?;
    
    // Calculate queue position based on priority
    // For simplicity, we'll use the transaction's database ID as a proxy for position
    // In a real implementation, you'd want to calculate this based on priority and existing queue
    let queue_length = queue_manager.queue_length(queue_name).await?;
    
    // Simple position calculation (in real implementation, consider priority ordering)
    let queue_position = if transaction.priority > 5 {
        // High priority goes to front third of queue
        (queue_length / 3).max(1)
    } else if transaction.priority > 0 {
        // Medium priority goes to middle
        (queue_length / 2).max(1)
    } else {
        // Low/no priority goes to end
        queue_length
    };
    
    // Step 6: Calculate estimated processing time
    // Solana constraint: 20 accounts per 400ms block = 3000 accounts/minute theoretical max
    // Realistic processing: ~400ms per block = 0.4 seconds per batch of 20
    let estimated_processing_time_seconds = (queue_position / 20).max(1) * 1; // Optimistic: 1 second per batch
    
    let response = SubmitTransactionResponse {
        transaction_id: transaction.id,
        queue_position,
        estimated_processing_time_seconds,
        status: transaction.status,
    };
    
    Ok((headers, Json(response)).into_response())
}