#![cfg(feature = "serverless")]

use runpod_sdk::RunpodConfig;
use runpod_sdk::serverless::{
    BatchFailureCode, BatchRequestInput, BatchRequestStatus, BatchStatus, ServerlessEndpoint,
};
use serde_json::json;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn setup() -> (MockServer, ServerlessEndpoint) {
    let server = MockServer::start().await;
    let client = RunpodConfig::builder()
        .with_api_key("k")
        .with_api_url(server.uri())
        .build_client()
        .unwrap();
    (server, ServerlessEndpoint::new("ep", client))
}

#[test]
fn status_serde_and_final() {
    assert_eq!(
        serde_json::to_string(&BatchStatus::Finalized).unwrap(),
        "\"FINALIZED\""
    );
    let s: BatchStatus = serde_json::from_str("\"CANCELLED\"").unwrap();
    assert!(s.is_final());
    assert!(!BatchStatus::Draft.is_final());
    assert!(!BatchStatus::Finalized.is_final());
    let c: BatchFailureCode = serde_json::from_str("\"ALL_BATCH_WORKERS_UNHEALTHY\"").unwrap();
    assert_eq!(c, BatchFailureCode::AllBatchWorkersUnhealthy);
}

#[tokio::test]
async fn create_batch_sends_bare_array() {
    let (server, ep) = setup().await;
    Mock::given(method("POST"))
        .and(path("/ep/batch"))
        .and(header("authorization", "Bearer k"))
        .and(body_json(json!([{"input": {"text": "fox"}}])))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id":"b1","status":"DRAFT"})))
        .expect(1)
        .mount(&server)
        .await;
    let created = ep
        .create_batch(&[BatchRequestInput::new(&json!({"text": "fox"})).unwrap()])
        .await
        .unwrap();
    assert_eq!(created.id, "b1");
    assert_eq!(created.status, BatchStatus::Draft);
}

#[tokio::test]
async fn create_empty_batch() {
    let (server, ep) = setup().await;
    Mock::given(method("POST"))
        .and(path("/ep/batch"))
        .and(body_json(json!([])))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id":"b2","status":"DRAFT"})))
        .expect(1)
        .mount(&server)
        .await;
    assert_eq!(ep.create_batch(&[]).await.unwrap().id, "b2");
}

#[tokio::test]
async fn append_finalize_cancel_rename_remove() {
    let (server, ep) = setup().await;
    Mock::given(method("POST"))
        .and(path("/ep/batch/b1/requests"))
        .and(body_json(json!({"requests": [{"input": {"a": 1}}]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/ep/batch/b1/finalize"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/ep/batch/b1/cancel"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/ep/batch/b1"))
        .and(body_json(json!({"name": "nightly"})))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/ep/batch/b1/requests/r1"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    ep.add_batch_requests("b1", &[json!({"a": 1}).into()])
        .await
        .unwrap();
    ep.finalize_batch("b1").await.unwrap();
    ep.cancel_batch("b1").await.unwrap();
    ep.rename_batch("b1", "nightly").await.unwrap();
    ep.remove_batch_request("b1", "r1").await.unwrap();
}

#[tokio::test]
async fn get_batch_and_failed_fields() {
    let (server, ep) = setup().await;
    Mock::given(method("GET"))
        .and(path("/ep/batch/b1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "b1", "endpointId": "ep", "status": "FAILED",
            "requestTotal": 100, "requestInProgress": 0,
            "requestCompleted": 80, "requestFailed": 11,
            "createdAt": 1700000000000u64, "name": "n",
            "failureCode": "REQUEST_FAILURE_LIMIT",
            "failedAt": 1700000001000u64, "failedWorkerIds": ["w1"]
        })))
        .mount(&server)
        .await;
    let b = ep.get_batch("b1").await.unwrap();
    assert_eq!(b.status, BatchStatus::Failed);
    assert_eq!(b.request_total, 100);
    assert_eq!(b.request_failed, 11);
    assert_eq!(b.failure_code, Some(BatchFailureCode::RequestFailureLimit));
    assert_eq!(b.failed_worker_ids.unwrap(), vec!["w1"]);
    assert_eq!(b.created_at, Some(1700000000000));
}

#[tokio::test]
async fn list_batches_bare_and_wrapped() {
    let (server, ep) = setup().await;
    let item = json!({"id":"b1","status":"DRAFT","requestTotal":0});
    Mock::given(method("GET"))
        .and(path("/ep/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([item.clone()])))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    assert_eq!(ep.list_batches().await.unwrap().len(), 1);
    Mock::given(method("GET"))
        .and(path("/ep/batch"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"batches": [item.clone(), item]})),
        )
        .mount(&server)
        .await;
    assert_eq!(ep.list_batches().await.unwrap().len(), 2);
}

#[tokio::test]
async fn get_batch_requests_paginated() {
    let (server, ep) = setup().await;
    Mock::given(method("GET"))
        .and(path("/ep/batch/b1/requests"))
        .and(query_param("offset", "0"))
        .and(query_param("limit", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "requests": [
                {"id":"r1","status":"COMPLETED","output":{"x":1},"delayTime":5,"executionTime":10},
                {"id":"r2","status":"FAILED","error":"boom","delayTime":6,"executionTime":1}
            ],
            "total": 3, "offset": 0, "limit": 2, "hasMore": true
        })))
        .expect(1)
        .mount(&server)
        .await;
    let page = ep.get_batch_requests("b1", 0, 2).await.unwrap();
    assert!(page.has_more);
    assert_eq!(page.total, 3);
    assert_eq!(page.requests[0].status, BatchRequestStatus::Completed);
    assert_eq!(page.requests[0].output, Some(json!({"x":1})));
    assert_eq!(page.requests[1].error, Some(json!("boom")));
    assert_eq!(page.requests[1].execution_time, Some(1));
}

#[tokio::test]
async fn http_error_propagates() {
    let (server, ep) = setup().await;
    Mock::given(method("POST"))
        .and(path("/ep/batch/b1/finalize"))
        .respond_with(ResponseTemplate::new(409))
        .mount(&server)
        .await;
    assert!(ep.finalize_batch("b1").await.is_err());
}
