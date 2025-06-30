mod common;

use common::*;
use reqwest::StatusCode;
use serde_json::{json, Value};
use std::time::Duration;
use tokio::time::sleep;

/// Test extremely large transaction data
#[tokio::test]
async fn test_extremely_large_payload() {
    TestEnvironment::validate_test_environment().await;
    
    let client = TestClient::new();
    let account_id = TestData::unique_account_id();
    
    // Create 10MB payload (should likely be rejected)
    let large_data = "x".repeat(10 * 1024 * 1024);
    let transaction_data = json!({
        "type": "stress_test",
        "large_field": large_data
    });
    
    let response = client
        .submit_transaction(&account_id, transaction_data, None)
        .await
        .expect("Failed to send request");
    
    // Should either reject with 413 (Payload Too Large) or 400 (Bad Request) or handle gracefully
    match response.status() {
        StatusCode::OK => {
            println!("✅ System handled 10MB payload successfully");
        },
        StatusCode::PAYLOAD_TOO_LARGE => {
            println!("✅ System correctly rejected large payload with 413");
        },
        StatusCode::BAD_REQUEST => {
            println!("✅ System rejected large payload with 400");
        },
        status => {
            println!("⚠️ Unexpected status for large payload: {}", status);
        }
    }
}

/// Test malformed JSON with various edge cases
#[tokio::test]
async fn test_malformed_json_edge_cases() {
    TestEnvironment::validate_test_environment().await;
    
    let client = reqwest::Client::new();
    let url = format!("{}/v1/transactions/submit", API_BASE_URL);
    
    let malformed_payloads = vec![
        ("empty_body", ""),
        ("only_whitespace", "   \n\t  "),
        ("incomplete_json", "{\"account_id\":"),
        ("invalid_unicode", "{\"account_id\":\"test\",\"data\":\"\\uDC00\"}"),
        ("extremely_nested", &format!("{{{}}}", "\"a\":{".repeat(1000) + &"\"b\":1" + &"}".repeat(1000))),
        ("null_bytes", "{\"account_id\":\"test\\u0000\",\"data\":null}"),
        ("very_long_string", &format!("{{\"account_id\":\"{}\",\"data\":\"test\"}}", "x".repeat(100000))),
    ];
    
    for (test_name, payload) in malformed_payloads {
        println!("Testing malformed JSON: {}", test_name);
        
        let response = client
            .post(&url)
            .header("content-type", "application/json")
            .body(payload)
            .send()
            .await
            .expect("Failed to send request");
        
        // Should return 400 Bad Request for malformed JSON
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "Malformed JSON '{}' should return 400 Bad Request",
            test_name
        );
    }
}

/// Test special characters and encoding in account IDs
#[tokio::test]
async fn test_special_character_account_ids() {
    TestEnvironment::validate_test_environment().await;
    
    let client = TestClient::new();
    let transaction_data = TestData::sample_transaction_data();
    
    let special_account_ids = vec![
        "test-account-123",          // Hyphens
        "test_account_123",          // Underscores  
        "test.account.123",          // Dots
        "test@account.com",          // Email format
        "test/account/123",          // Slashes
        "test account 123",          // Spaces
        "test\taccount\n123",        // Whitespace chars
        "тест-аккаунт-123",         // Cyrillic
        "测试账户123",                // Chinese
        "🚀rocket🚀",               // Emojis
        "account_with_very_long_name_that_exceeds_normal_limits_but_might_still_be_valid_depending_on_implementation",
        "",                          // Empty string
        " ",                         // Single space
        "null",                      // String "null"
        "undefined",                 // String "undefined"
    ];
    
    for account_id in special_account_ids {
        println!("Testing account ID: '{}'", account_id);
        
        let response = client
            .submit_transaction(account_id, transaction_data.clone(), None)
            .await
            .expect("Failed to send request");
        
        // Should either accept or reject with appropriate error
        match response.status() {
            StatusCode::OK => {
                println!("  ✅ Accepted special account ID");
            },
            StatusCode::BAD_REQUEST => {
                println!("  ⚠️ Rejected special account ID with 400");
            },
            status => {
                println!("  ❓ Unexpected status for special account ID: {}", status);
            }
        }
    }
}

/// Test extreme priority values
#[tokio::test]
async fn test_extreme_priority_values() {
    TestEnvironment::validate_test_environment().await;
    
    let client = TestClient::new();
    let account_id = TestData::unique_account_id();
    let transaction_data = TestData::sample_transaction_data();
    
    let extreme_priorities = vec![
        i32::MIN,      // Minimum i32
        i32::MAX,      // Maximum i32
        -1000000,      // Large negative
        1000000,       // Large positive
        0,             // Zero
        -1,            // Negative one
    ];
    
    for priority in extreme_priorities {
        println!("Testing priority: {}", priority);
        
        let response = client
            .submit_transaction(&account_id, transaction_data.clone(), Some(priority))
            .await
            .expect("Failed to send request");
        
        // System should handle extreme priorities gracefully
        match response.status() {
            StatusCode::OK => {
                println!("  ✅ Handled extreme priority successfully");
                
                // Verify response structure
                let body: Value = response.json().await.expect("Failed to parse JSON");
                assert!(body.get("transaction_id").is_some());
                assert!(body.get("queue_position").is_some());
            },
            StatusCode::BAD_REQUEST => {
                println!("  ⚠️ Rejected extreme priority with 400");
            },
            status => {
                println!("  ❓ Unexpected status for extreme priority: {}", status);
            }
        }
    }
}

/// Test deeply nested transaction data
#[tokio::test]
async fn test_deeply_nested_transaction_data() {
    TestEnvironment::validate_test_environment().await;
    
    let client = TestClient::new();
    let account_id = TestData::unique_account_id();
    
    // Create deeply nested JSON (100 levels deep)
    let mut nested_data = json!("deep_value");
    for i in 0..100 {
        nested_data = json!({
            format!("level_{}", i): nested_data
        });
    }
    
    let response = client
        .submit_transaction(&account_id, nested_data, None)
        .await
        .expect("Failed to send request");
    
    // Should handle deep nesting gracefully
    match response.status() {
        StatusCode::OK => {
            println!("✅ Handled deeply nested data successfully");
        },
        StatusCode::BAD_REQUEST => {
            println!("⚠️ Rejected deeply nested data (may have depth limits)");
        },
        status => {
            println!("❓ Unexpected status for deeply nested data: {}", status);
        }
    }
}

/// Test concurrent requests from same account with same data
#[tokio::test]
async fn test_duplicate_concurrent_requests() {
    TestEnvironment::validate_test_environment().await;
    
    let account_id = TestData::unique_account_id();
    let transaction_data = TestData::sample_transaction_data();
    
    // Submit 10 identical concurrent requests
    let mut handles = Vec::new();
    for _ in 0..10 {
        let client = TestClient::new();
        let account_id = account_id.clone();
        let data = transaction_data.clone();
        
        let handle = tokio::spawn(async move {\n            client.submit_transaction(&account_id, data, None).await\n        });\n        \n        handles.push(handle);\n    }\n    \n    // Collect results\n    let mut successes = 0;\n    let mut rate_limits = 0;\n    let mut errors = 0;\n    let mut transaction_ids = std::collections::HashSet::new();\n    \n    for handle in handles {\n        let result = handle.await.expect(\"Task failed\");\n        match result {\n            Ok(response) => {\n                match response.status() {\n                    StatusCode::OK => {\n                        successes += 1;\n                        let body: Value = response.json().await.expect(\"Failed to parse JSON\");\n                        let tx_id = body[\"transaction_id\"].as_str().unwrap();\n                        transaction_ids.insert(tx_id.to_string());\n                    },\n                    StatusCode::TOO_MANY_REQUESTS => rate_limits += 1,\n                    _ => errors += 1,\n                }\n            },\n            Err(_) => errors += 1,\n        }\n    }\n    \n    println!(\"Duplicate concurrent requests: {} success, {} rate limited, {} errors\", \n             successes, rate_limits, errors);\n    \n    // All successful requests should have unique transaction IDs\n    assert_eq!(transaction_ids.len(), successes, \"All successful requests should have unique transaction IDs\");\n    \n    // Should have some successful submissions\n    assert!(successes > 0, \"Should have at least some successful submissions\");\n}\n\n/// Test request timeout handling\n#[tokio::test]\nasync fn test_client_timeout_handling() {\n    TestEnvironment::validate_test_environment().await;\n    \n    let client = reqwest::Client::builder()\n        .timeout(Duration::from_millis(100)) // Very short timeout\n        .build()\n        .expect(\"Failed to create client\");\n    \n    let url = format!(\"{}/v1/transactions/submit\", API_BASE_URL);\n    let request_data = json!({\n        \"account_id\": TestData::unique_account_id(),\n        \"transaction_data\": TestData::sample_transaction_data()\n    });\n    \n    let result = client\n        .post(&url)\n        .json(&request_data)\n        .send()\n        .await;\n    \n    // Should either succeed quickly or timeout\n    match result {\n        Ok(response) => {\n            println!(\"✅ Request completed within 100ms timeout: {}\", response.status());\n        },\n        Err(e) if e.is_timeout() => {\n            println!(\"⚠️ Request timed out as expected with short timeout\");\n        },\n        Err(e) => {\n            println!(\"❓ Unexpected error: {}\", e);\n        }\n    }\n}\n\n/// Test handling of null and undefined values\n#[tokio::test]\nasync fn test_null_undefined_values() {\n    TestEnvironment::validate_test_environment().await;\n    \n    let client = reqwest::Client::new();\n    let url = format!(\"{}/v1/transactions/submit\", API_BASE_URL);\n    \n    let test_payloads = vec![\n        (\"null_transaction_data\", json!({\n            \"account_id\": \"test_account\",\n            \"transaction_data\": null\n        })),\n        (\"null_account_id\", json!({\n            \"account_id\": null,\n            \"transaction_data\": {\"type\": \"test\"}\n        })),\n        (\"null_priority\", json!({\n            \"account_id\": \"test_account\",\n            \"transaction_data\": {\"type\": \"test\"},\n            \"priority\": null\n        })),\n        (\"missing_fields\", json!({})),\n        (\"extra_fields\", json!({\n            \"account_id\": \"test_account\",\n            \"transaction_data\": {\"type\": \"test\"},\n            \"extra_field\": \"should_be_ignored\",\n            \"another_extra\": 123\n        })),\n    ];\n    \n    for (test_name, payload) in test_payloads {\n        println!(\"Testing payload: {}\", test_name);\n        \n        let response = client\n            .post(&url)\n            .json(&payload)\n            .send()\n            .await\n            .expect(\"Failed to send request\");\n        \n        // Should handle null/missing values appropriately\n        match response.status() {\n            StatusCode::OK => {\n                println!(\"  ✅ Accepted payload with null/missing values\");\n            },\n            StatusCode::BAD_REQUEST => {\n                println!(\"  ⚠️ Rejected payload with null/missing values (expected)\");\n            },\n            status => {\n                println!(\"  ❓ Unexpected status for null/missing values: {}\", status);\n            }\n        }\n    }\n}\n\n/// Test system behavior when database is under stress\n#[tokio::test]\n#[ignore] // Only run when testing database limits\nasync fn test_database_stress_handling() {\n    TestEnvironment::validate_test_environment().await;\n    \n    println!(\"Testing database stress handling...\");\n    \n    let client = TestClient::new();\n    let base_data = TestData::sample_transaction_data();\n    \n    // Rapid fire many requests to stress database connections\n    let mut handles = Vec::new();\n    for i in 0..1000 {\n        let client = TestClient::new();\n        let account_id = format!(\"db_stress_{}\", i % 10);\n        let mut data = base_data.clone();\n        data[\"stress_id\"] = json!(i);\n        \n        let handle = tokio::spawn(async move {\n            client.submit_transaction(&account_id, data, None).await\n        });\n        \n        handles.push(handle);\n        \n        // No delay - stress the system\n    }\n    \n    let mut successes = 0;\n    let mut failures = 0;\n    \n    for handle in handles {\n        match handle.await {\n            Ok(Ok(response)) if response.status() == StatusCode::OK => successes += 1,\n            _ => failures += 1,\n        }\n    }\n    \n    println!(\"Database stress test: {} successes, {} failures\", successes, failures);\n    \n    // System should handle at least some requests even under stress\n    assert!(successes > 0, \"Should handle at least some requests under database stress\");\n    \n    // Failure rate should not be too high\n    let failure_rate = failures as f64 / (successes + failures) as f64;\n    assert!(failure_rate < 0.5, \"Failure rate should be less than 50% under stress, got {:.1}%\", failure_rate * 100.0);\n}\n\n/// Test Redis connection failure scenarios\n#[tokio::test]\n#[ignore] // Only run when simulating Redis failures\nasync fn test_redis_failure_resilience() {\n    // Note: This test would require stopping Redis mid-test\n    // It's marked as ignored since it requires manual intervention\n    \n    println!(\"Testing Redis failure resilience...\");\n    println!(\"Note: This test requires manually stopping Redis during execution\");\n    \n    TestEnvironment::validate_test_environment().await;\n    \n    let client = TestClient::new();\n    let account_id = TestData::unique_account_id();\n    let transaction_data = TestData::sample_transaction_data();\n    \n    // Submit some requests before Redis failure\n    for i in 0..5 {\n        let mut data = transaction_data.clone();\n        data[\"pre_failure\"] = json!(i);\n        \n        let result = client.submit_transaction(&account_id, data, None).await;\n        match result {\n            Ok(response) => println!(\"Pre-failure request {}: {}\", i, response.status()),\n            Err(e) => println!(\"Pre-failure request {} failed: {}\", i, e),\n        }\n        \n        sleep(Duration::from_secs(1)).await;\n    }\n    \n    println!(\"\\n⚠️  Now stop Redis with: docker-compose stop redis\");\n    println!(\"Press Enter to continue testing...\");\n    \n    // Wait for manual intervention\n    sleep(Duration::from_secs(10)).await;\n    \n    // Test behavior during Redis failure\n    for i in 0..5 {\n        let mut data = transaction_data.clone();\n        data[\"during_failure\"] = json!(i);\n        \n        let result = client.submit_transaction(&account_id, data, None).await;\n        match result {\n            Ok(response) => println!(\"During-failure request {}: {}\", i, response.status()),\n            Err(e) => println!(\"During-failure request {} failed: {}\", i, e),\n        }\n        \n        sleep(Duration::from_secs(1)).await;\n    }\n    \n    println!(\"✅ Redis failure resilience test completed\");\n    println!(\"   Remember to restart Redis: docker-compose start redis\");\n}"