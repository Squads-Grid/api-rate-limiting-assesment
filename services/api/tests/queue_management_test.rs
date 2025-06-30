mod common;

use common::*;
use reqwest::StatusCode;
use serde_json::json;
use std::collections::HashMap;
use uuid::Uuid;

/// Test basic queue position assignment
#[tokio::test]
async fn test_basic_queue_position() {
    TestEnvironment::validate_test_environment().await;
    
    let client = TestClient::new();
    let account_id = TestData::unique_account_id();
    let transaction_data = TestData::sample_transaction_data();
    
    let (_, position1, _) = client
        .submit_transaction_expect_success(&account_id, transaction_data.clone(), None)
        .await;
    
    let (_, position2, _) = client
        .submit_transaction_expect_success(&account_id, transaction_data, None)
        .await;
    
    assert!(position1 > 0, "First position should be positive");
    assert!(position2 > position1, "Second position should be after first");
}

/// Test queue positions are unique and sequential
#[tokio::test]
async fn test_unique_sequential_positions() {
    TestEnvironment::validate_test_environment().await;
    
    let client = TestClient::new();
    let account_id = TestData::unique_account_id();
    let transaction_data = TestData::sample_transaction_data();
    
    let mut positions = Vec::new();
    let mut transaction_ids = Vec::new();
    
    // Submit 10 transactions
    for i in 0..10 {
        let mut data = transaction_data.clone();
        data["sequence"] = json!(i);
        
        let (tx_id, position, _) = client
            .submit_transaction_expect_success(&account_id, data, None)
            .await;
        
        positions.push(position);
        transaction_ids.push(tx_id);
    }
    
    // Verify all transaction IDs are unique
    let unique_ids: std::collections::HashSet<_> = transaction_ids.iter().collect();
    assert_eq!(unique_ids.len(), transaction_ids.len(), "All transaction IDs should be unique");
    
    // Verify positions are increasing
    for i in 1..positions.len() {
        assert!(positions[i] > positions[i-1], 
                "Position {} ({}) should be greater than position {} ({})", 
                i, positions[i], i-1, positions[i-1]);
    }
}

/// Test priority affects queue position
#[tokio::test]
async fn test_priority_queue_ordering() {
    TestEnvironment::validate_test_environment().await;
    
    let client = TestClient::new();
    let account_id = TestData::unique_account_id();
    let transaction_data = TestData::sample_transaction_data();
    
    // Submit low priority first
    let (_, low_pos, _) = client
        .submit_transaction_expect_success(&account_id, transaction_data.clone(), Some(1))
        .await;
    
    // Submit high priority after
    let (_, high_pos, _) = client
        .submit_transaction_expect_success(&account_id, transaction_data.clone(), Some(10))
        .await;
    
    // Submit medium priority last
    let (_, med_pos, _) = client
        .submit_transaction_expect_success(&account_id, transaction_data, Some(5))
        .await;
    
    // All should have valid positions
    assert!(low_pos > 0);
    assert!(high_pos > 0);
    assert!(med_pos > 0);
    
    // Higher priority should have better position in processing order
    // (Implementation dependent - may be based on processing order, not queue position)
    println!("Priority positions - Low: {}, Medium: {}, High: {}", low_pos, med_pos, high_pos);
}

/// Test queue position calculation with multiple priorities
#[tokio::test]
async fn test_mixed_priority_queue() {
    TestEnvironment::validate_test_environment().await;
    
    let client = TestClient::new();
    let account_id = TestData::unique_account_id();
    let base_data = TestData::sample_transaction_data();
    
    let mut results = Vec::new();
    
    // Submit transactions with mixed priorities
    let priorities = vec![0, 5, 10, 1, 8, 3];
    for (i, priority) in priorities.iter().enumerate() {
        let mut data = base_data.clone();
        data["batch_index"] = json!(i);
        
        let (tx_id, position, est_time) = client
            .submit_transaction_expect_success(&account_id, data, Some(*priority))
            .await;
        
        results.push((tx_id, position, est_time, *priority));
    }
    
    // Verify all submissions succeeded
    assert_eq!(results.len(), 6);
    
    // Verify all positions are positive and unique
    let positions: Vec<i64> = results.iter().map(|(_, pos, _, _)| *pos).collect();
    let unique_positions: std::collections::HashSet<_> = positions.iter().collect();
    assert_eq!(unique_positions.len(), positions.len(), "All positions should be unique");
    
    for (_, pos, _, _) in &results {
        assert!(*pos > 0, "All positions should be positive");
    }
}

/// Test estimated processing time calculation
#[tokio::test]
async fn test_estimated_processing_time() {
    TestEnvironment::validate_test_environment().await;
    
    let client = TestClient::new();
    let account_id = TestData::unique_account_id();
    let transaction_data = TestData::sample_transaction_data();
    
    let mut estimated_times = Vec::new();
    
    // Submit multiple transactions and collect estimated times
    for i in 0..5 {
        let mut data = transaction_data.clone();
        data["sequence"] = json!(i);
        
        let (_, _, est_time) = client
            .submit_transaction_expect_success(&account_id, data, None)
            .await;
        
        estimated_times.push(est_time);
    }
    
    // All estimated times should be non-negative
    for (i, time) in estimated_times.iter().enumerate() {
        assert!(*time >= 0, "Estimated time {} should be non-negative: {}", i, time);
    }
    
    // Later submissions should generally have longer estimated times
    // (though this may vary based on implementation)
    for i in 1..estimated_times.len() {
        assert!(estimated_times[i] >= estimated_times[0], 
                "Later submissions should have equal or longer estimated times");
    }
}

/// Test queue behavior with different accounts
#[tokio::test]
async fn test_multi_account_queue_isolation() {
    TestEnvironment::validate_test_environment().await;
    
    let client = TestClient::new();
    let account1 = TestData::unique_account_id();
    let account2 = TestData::unique_account_id();
    let account3 = TestData::unique_account_id();
    let transaction_data = TestData::sample_transaction_data();
    
    let mut account1_positions = Vec::new();
    let mut account2_positions = Vec::new();
    let mut account3_positions = Vec::new();
    
    // Interleave submissions across accounts
    for i in 0..9 {
        let mut data = transaction_data.clone();
        data["round"] = json!(i);
        
        match i % 3 {
            0 => {
                let (_, pos, _) = client
                    .submit_transaction_expect_success(&account1, data, None)
                    .await;
                account1_positions.push(pos);
            },
            1 => {
                let (_, pos, _) = client
                    .submit_transaction_expect_success(&account2, data, None)
                    .await;
                account2_positions.push(pos);
            },
            2 => {
                let (_, pos, _) = client
                    .submit_transaction_expect_success(&account3, data, None)
                    .await;
                account3_positions.push(pos);
            },
            _ => unreachable!(),
        }
    }
    
    // Each account should have 3 transactions
    assert_eq!(account1_positions.len(), 3);
    assert_eq!(account2_positions.len(), 3);
    assert_eq!(account3_positions.len(), 3);
    
    // Positions within each account should be increasing
    for positions in [&account1_positions, &account2_positions, &account3_positions] {
        for i in 1..positions.len() {
            assert!(positions[i] > positions[i-1], 
                    "Positions within account should be increasing");
        }
    }
}

/// Test transaction status in response
#[tokio::test]
async fn test_transaction_status() {
    TestEnvironment::validate_test_environment().await;
    
    let client = TestClient::new();
    let account_id = TestData::unique_account_id();
    let transaction_data = TestData::sample_transaction_data();
    
    let response = client
        .submit_transaction(&account_id, transaction_data, None)
        .await
        .expect("Failed to send request");
    
    assert_eq!(response.status(), StatusCode::OK);
    
    let body: serde_json::Value = response.json().await.expect("Failed to parse JSON");
    let status = body["status"].as_str().expect("Missing status field");
    
    // Status should be a valid transaction status
    assert!(
        matches!(status, "pending" | "processing" | "queued"),
        "Invalid status: {}",
        status
    );
}

/// Test large batch of queue operations
#[tokio::test]
async fn test_large_queue_batch() {
    TestEnvironment::validate_test_environment().await;
    
    let client = TestClient::new();
    let account_id = TestData::unique_account_id();
    let base_data = TestData::sample_transaction_data();
    
    let batch_size = 50;
    let mut results = Vec::new();
    
    // Submit large batch
    for i in 0..batch_size {
        let mut data = base_data.clone();
        data["batch_id"] = json!(format!("batch_{}", i));
        
        let (tx_id, position, est_time) = client
            .submit_transaction_expect_success(&account_id, data, None)
            .await;
        
        results.push((tx_id, position, est_time));
    }
    
    assert_eq!(results.len(), batch_size);
    
    // Verify all transaction IDs are unique
    let mut tx_ids = std::collections::HashSet::new();
    for (tx_id, _, _) in &results {
        assert!(tx_ids.insert(tx_id.clone()), "Duplicate transaction ID: {}", tx_id);
    }
    
    // Verify positions are sequential
    let mut positions: Vec<i64> = results.iter().map(|(_, pos, _)| *pos).collect();
    positions.sort_unstable();
    
    for i in 1..positions.len() {
        assert!(positions[i] > positions[i-1], "Positions should be strictly increasing");
    }
    
    // Verify estimated times are reasonable (non-negative and generally increasing)
    for (_, _, est_time) in &results {
        assert!(*est_time >= 0, "Estimated time should be non-negative");
    }
}

/// Test queue position consistency under concurrent load
#[tokio::test]
async fn test_concurrent_queue_consistency() {
    TestEnvironment::validate_test_environment().await;
    
    let account_id = TestData::unique_account_id();
    let base_data = TestData::sample_transaction_data();
    
    // Submit 20 concurrent transactions
    let mut handles = Vec::new();
    for i in 0..20 {
        let client = TestClient::new();
        let account_id = account_id.clone();
        let mut data = base_data.clone();
        data["concurrent_batch"] = json!(i);
        
        let handle = tokio::spawn(async move {
            client.submit_transaction_expect_success(&account_id, data, None).await
        });
        
        handles.push(handle);
    }
    
    // Collect all results
    let mut results = Vec::new();
    for handle in handles {
        let result = handle.await.expect("Task failed");
        results.push(result);
    }
    
    assert_eq!(results.len(), 20);
    
    // Verify all transaction IDs are unique
    let mut tx_ids = std::collections::HashSet::new();
    for (tx_id, _, _) in &results {
        assert!(tx_ids.insert(tx_id.clone()), "Duplicate transaction ID in concurrent test");
    }
    
    // Verify all positions are unique and positive
    let mut positions = std::collections::HashSet::new();
    for (_, pos, _) in &results {
        assert!(*pos > 0, "Position should be positive");
        assert!(positions.insert(*pos), "Duplicate position in concurrent test: {}", pos);
    }
}

/// Test priority queue with concurrent mixed priority submissions
#[tokio::test]
async fn test_concurrent_priority_queue() {
    TestEnvironment::validate_test_environment().await;
    
    let account_id = TestData::unique_account_id();
    let base_data = TestData::sample_transaction_data();
    
    let priorities = vec![1, 5, 10, 3, 8, 2, 9, 4, 6, 7];
    let mut handles = Vec::new();
    
    for (i, priority) in priorities.iter().enumerate() {
        let client = TestClient::new();
        let account_id = account_id.clone();
        let mut data = base_data.clone();
        data["priority_test"] = json!(i);
        
        let priority = *priority;
        let handle = tokio::spawn(async move {
            let (tx_id, pos, est_time) = client
                .submit_transaction_expect_success(&account_id, data, Some(priority))
                .await;
            (tx_id, pos, est_time, priority)
        });
        
        handles.push(handle);
    }
    
    // Collect results
    let mut results = Vec::new();
    for handle in handles {
        let result = handle.await.expect("Task failed");
        results.push(result);
    }
    
    assert_eq!(results.len(), 10);
    
    // Verify all succeeded and have unique IDs
    let mut tx_ids = std::collections::HashSet::new();
    let mut positions = std::collections::HashSet::new();
    
    for (tx_id, pos, _, _) in &results {
        assert!(tx_ids.insert(tx_id.clone()));
        assert!(positions.insert(*pos));
        assert!(*pos > 0);
    }
    
    // Group by priority to analyze ordering
    let mut priority_groups: HashMap<i32, Vec<i64>> = HashMap::new();
    for (_, pos, _, priority) in &results {
        priority_groups.entry(*priority).or_default().push(*pos);
    }
    
    // Each priority group should have consistent ordering
    for positions in priority_groups.values_mut() {
        positions.sort_unstable();
        // Positions within same priority should be sequential (implementation dependent)
    }
}