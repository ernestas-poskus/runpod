//! Wire-level behaviour of the REST v2 client against a mock server: the
//! paths, methods, query encoding and status handling the v2 API defines.
//! Payloads come from the examples in `openapi.json`, so the mocks answer
//! exactly what the real API documents.

use runpod_sdk::model::*;
use runpod_sdk::service::{CatalogService, PodsService, ServerlessService};
use runpod_sdk::{Error, RunpodClient, RunpodConfig};
use serde_json::{Value, json};
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// The first documented example for `method path` answering `status`.
fn spec_example(path: &str, method: &str, status: &str) -> Value {
    let spec: Value = serde_json::from_str(include_str!("../openapi.json")).unwrap();
    let content = &spec["paths"][path][method]["responses"][status]["content"]["application/json"];
    let examples = content["examples"]
        .as_object()
        .expect("operation has examples");
    examples.values().next().unwrap()["value"].clone()
}

async fn client(server: &MockServer) -> RunpodClient {
    RunpodConfig::builder()
        .with_api_key("test-api-key")
        .with_rest_url(server.uri())
        .build_client()
        .unwrap()
}

#[test]
fn defaults_point_at_v2_hosts() {
    // v1 (rest.runpod.io/v1) was retired on 2026-11-15; management calls go
    // to api.runpod.io/v2 and serverless job calls to api.runpod.ai/v2.
    let config = RunpodConfig::builder().with_api_key("k").build().unwrap();
    assert_eq!(config.rest_url(), "https://api.runpod.io/v2");
}

#[tokio::test]
async fn list_pods_sends_cursor_and_json_filters_and_reads_pagination() {
    let server = MockServer::start().await;
    let mut page = spec_example("/v2/pods", "get", "200");
    page["pagination"] = json!({"nextCursor": "c2", "hasNextPage": true});
    Mock::given(method("GET"))
        .and(path("/pods"))
        .and(header("authorization", "Bearer test-api-key"))
        .and(query_param("cursor", "c1"))
        .and(query_param("limit", "50"))
        .and(query_param("filters", r#"{"tags":[{"key":"env"}]}"#))
        .respond_with(ResponseTemplate::new(200).set_body_json(page))
        .expect(1)
        .mount(&server)
        .await;

    let query = ListPodsQuery {
        cursor: Some("c1".into()),
        limit: Some(50),
        filters: Some(ResourceFilters {
            tags: Some(vec![TagCondition {
                key: "env".into(),
                values: None,
            }]),
        }),
        ..Default::default()
    };
    let page = client(&server).await.list_pods(query).await.unwrap();
    assert!(page.pagination.has_next_page);
    assert_eq!(page.pagination.next_cursor.as_deref(), Some("c2"));
}

#[tokio::test]
async fn create_pod_tells_a_started_pod_from_a_queued_one() {
    // 201 = the pod exists; 202 = it waits for capacity. Callers must be able
    // to tell them apart, so the two bodies are not merged into one type.
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/pods"))
        .respond_with(
            ResponseTemplate::new(202).set_body_json(spec_example("/v2/pods", "post", "202")),
        )
        .mount(&server)
        .await;
    let body: CreatePodRequest = serde_json::from_value(json!({"name": "p"})).unwrap();
    let created = client(&server).await.create_pod(body).await.unwrap();
    assert!(
        matches!(created, CreatePodResponse::Accepted(_)),
        "{created:?}"
    );
}

#[tokio::test]
async fn pod_action_posts_the_action_and_accepts_an_empty_204() {
    // terminate answers 204 with no body; it must not be a decode error.
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/pods/p1/action"))
        .and(body_json(json!({"action": "terminate"})))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    let result = client(&server)
        .await
        .pod_action(
            "p1",
            PodActionRequest {
                action: PodAction::Terminate,
            },
        )
        .await
        .unwrap();
    assert_eq!(result, None);
}

#[tokio::test]
async fn update_pod_patches_and_sends_explicit_null_to_clear_a_field() {
    // `registry: null` removes the registry credential; leaving it out keeps it.
    let server = MockServer::start().await;
    Mock::given(method("PATCH"))
        .and(path("/pods/p1"))
        .and(body_json(json!({"registry": null, "name": "renamed"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(spec_example(
            "/v2/pods/{id}",
            "get",
            "200",
        )))
        .expect(1)
        .mount(&server)
        .await;
    let body = UpdatePodRequest {
        registry: Some(None),
        name: Some("renamed".into()),
        ..Default::default()
    };
    client(&server).await.update_pod("p1", body).await.unwrap();
}

#[tokio::test]
async fn problem_responses_become_api_errors_with_detail() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/serverless/missing"))
        .respond_with(
            ResponseTemplate::new(404)
                .insert_header("content-type", "application/problem+json")
                .set_body_json(
                    json!({"title": "Not Found", "status": 404, "detail": "endpoint not found"}),
                ),
        )
        .mount(&server)
        .await;
    let err = client(&server)
        .await
        .get_endpoint("missing")
        .await
        .unwrap_err();
    let Error::Api { status, problem } = err else {
        panic!("expected Error::Api, got {err:?}");
    };
    assert_eq!(status, 404);
    assert_eq!(problem.detail, "endpoint not found");
}

#[tokio::test]
async fn array_query_parameters_are_comma_joined() {
    // The spec declares these as style=form, explode=false.
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/catalog/gpus"))
        .and(query_param("countryCodes", "US,DE"))
        .respond_with(ResponseTemplate::new(200).set_body_json(spec_example(
            "/v2/catalog/gpus",
            "get",
            "200",
        )))
        .expect(1)
        .mount(&server)
        .await;
    let query = ListGpuTypesQuery {
        country_codes: Some(vec!["US".into(), "DE".into()]),
        ..Default::default()
    };
    client(&server).await.list_gpu_types(query).await.unwrap();
}

#[test]
fn unknown_enum_values_do_not_break_decoding() {
    // A status added by Runpod after this release must not fail the whole response.
    let status: PodStatus = serde_json::from_value(json!("SOME_FUTURE_STATUS")).unwrap();
    assert_eq!(status, PodStatus::Unknown);
}

#[tokio::test]
async fn pod_logs_stream_yields_events_and_resume_id() {
    let server = MockServer::start().await;
    let body = "id: e1\ndata: {\"ts\":\"t1\",\"source\":\"container\",\"line\":\"one\"}\n\n: keep-alive\n\nid: e2\ndata: {\"ts\":\"t2\",\"source\":\"system\",\"line\":\"two\"}\n\n";
    Mock::given(method("GET"))
        .and(path("/pods/p1/logs"))
        .and(header("Last-Event-ID", "e0"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(body, "text/event-stream"))
        .expect(1)
        .mount(&server)
        .await;
    let query = GetPodLogsQuery {
        last_event_id: Some("e0".into()),
        ..Default::default()
    };
    let mut stream = client(&server)
        .await
        .get_pod_logs("p1", query)
        .await
        .unwrap();
    let first = stream.next().await.unwrap().unwrap();
    assert_eq!(
        (first.id.as_deref(), first.line.as_str()),
        (Some("e1"), "one")
    );
    let second = stream.next().await.unwrap().unwrap();
    assert_eq!(second.id.as_deref(), Some("e2"));
    assert!(stream.next().await.unwrap().is_none());
}
