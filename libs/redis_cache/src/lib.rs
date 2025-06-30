use deadpool_redis::{redis::AsyncCommands, Config, Pool, Runtime};

pub type RedisPool = Pool;
pub type RedisConnection = deadpool_redis::Connection;

#[derive(Debug, thiserror::Error)]
pub enum RedisError {
    #[error("Redis pool error: {0}")]
    Pool(#[from] deadpool_redis::PoolError),
    
    #[error("Redis error: {0}")]
    Redis(#[from] deadpool_redis::redis::RedisError),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    
    #[error("Configuration error: {0}")]
    Config(String),
}

pub async fn create_pool(redis_url: &str) -> Result<RedisPool, RedisError> {
    let cfg = Config::from_url(redis_url);
    let pool = cfg.create_pool(Some(Runtime::Tokio1))
        .map_err(|e| RedisError::Config(e.to_string()))?;
    Ok(pool)
}

pub struct RateLimiter {
    pool: RedisPool,
}

impl RateLimiter {
    pub fn new(pool: RedisPool) -> Self {
        Self { pool }
    }

    pub async fn check_rate_limit(
        &self,
        key: &str,
        max_requests: u32,
        window_seconds: u64,
    ) -> Result<RateLimitResult, RedisError> {
        let mut conn = self.pool.get().await?;
        let current_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let window_start = current_time - window_seconds;
        let rate_limit_key = format!("rate_limit:{}", key);
        
        // Remove old entries from sorted set
        let _: i32 = deadpool_redis::redis::cmd("ZREMRANGEBYSCORE")
            .arg(&rate_limit_key)
            .arg(0.0)
            .arg(window_start as f64)
            .query_async(&mut *conn)
            .await?;
        
        // Count current requests in window
        let count: i32 = conn.zcount(&rate_limit_key, window_start as f64, current_time as f64).await?;
        
        if count >= max_requests as i32 {
            return Ok(RateLimitResult {
                allowed: false,
                remaining: 0,
                reset_at: current_time + window_seconds,
            });
        }
        
        // Add new request
        let _: i32 = conn.zadd(&rate_limit_key, current_time as f64, current_time).await?;
        let _: bool = conn.expire(&rate_limit_key, window_seconds as i64).await?;
        
        Ok(RateLimitResult {
            allowed: true,
            remaining: (max_requests as i32 - count - 1).max(0) as u32,
            reset_at: current_time + window_seconds,
        })
    }
}

#[derive(Debug, Clone)]
pub struct RateLimitResult {
    pub allowed: bool,
    pub remaining: u32,
    pub reset_at: u64,
}

pub struct QueueManager {
    pool: RedisPool,
}

impl QueueManager {
    pub fn new(pool: RedisPool) -> Self {
        Self { pool }
    }

    pub async fn enqueue(&self, queue_name: &str, data: &str) -> Result<i64, RedisError> {
        let mut conn = self.pool.get().await?;
        let position: i64 = conn.rpush(queue_name, data).await?;
        Ok(position)
    }

    pub async fn dequeue(&self, queue_name: &str) -> Result<Option<String>, RedisError> {
        let mut conn = self.pool.get().await?;
        let result: Option<String> = conn.lpop(queue_name, None).await?;
        Ok(result)
    }

    pub async fn queue_length(&self, queue_name: &str) -> Result<i64, RedisError> {
        let mut conn = self.pool.get().await?;
        let length: i64 = conn.llen(queue_name).await?;
        Ok(length)
    }

    pub async fn get_queue_position(&self, queue_name: &str, data: &str) -> Result<Option<i64>, RedisError> {
        let mut conn = self.pool.get().await?;
        let items: Vec<String> = conn.lrange(queue_name, 0, -1).await?;
        
        for (index, item) in items.iter().enumerate() {
            if item == data {
                return Ok(Some(index as i64 + 1));
            }
        }
        
        Ok(None)
    }
}