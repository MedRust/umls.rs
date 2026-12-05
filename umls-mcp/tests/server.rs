//! Test mcp server tool

use httpmock::MockServer;
use rmcp::{handler::server::wrapper::Parameters, model::CallToolResult};
use serde_json::Value;
use umls_client::config::Config;
use umls_mcp::server::{SourceAssertedRelationArgs, UmlsServer};

fn body(result: CallToolResult) -> Value {
    assert!(!result.is_error.unwrap_or(false));
    serde_json::from_str(&result.content[0].as_text().unwrap().text).unwrap()
}

fn server(base_url: &str) -> UmlsServer {
    let config = Config::builder("secret-test-key")
        .base_url(base_url.parse().unwrap())
        .build()
        .unwrap();
    UmlsServer::new(config, umls_http::reqwest::Client::default())
}

#[tokio::test]
async fn return_source_asserted_concept_relations() {
    _ = env_logger::builder().is_test(true).try_init();

    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/source/LNC/44255-8/relations")
                .query_param("apiKey", "secret-test-key")
                .query_param("pageSize", "1")
                .query_param("pageNumber", "1");

            let body = include_str!("./fixtures/source_asserted_relations_page_1.json");
            let body = serde_json::from_str::<Value>(body).unwrap();

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(body);
        })
        .await;

    let args = SourceAssertedRelationArgs::new(
        "LNC".into(),
        "44255-8".into(),
        false,
        false,
        Vec::new(),
        Vec::new(),
        Some(1),
        Some(1),
    );

    let result = server(&mock_server.base_url())
        .get_source_asserted_concept_relations(Parameters(args))
        .await;

    let body = body(result);

    assert!(body.is_array());
    let array = body
        .as_array()
        .expect("Should return array when is_array is true");
    assert!(!array.is_empty());
    let first = array
        .first()
        .expect("The list should contain at least one element when it's not empty");
    assert!(first.is_object());
    assert_eq!(first["ui"], "R150334726");
    assert_eq!(first["suppressible"], false);
    assert!(first["sourceUi"].is_null());
    assert_eq!(first["obsolete"], false);
    assert_eq!(first["sourceOriginated"], false);
    assert_eq!(first["rootSource"], "LNC");
    assert!(first["groupId"].is_null());
    assert_eq!(first["attributeCount"], 1);
    assert_eq!(
        first["relatedFromIdName"],
        "Feeling down, depressed, or hopeless in last 2W:Find:2W:^Patient:Ord"
    );
    assert_eq!(first["relationLabel"], "RO");
    assert_eq!(first["additionalRelationLabel"], "has_answer");
    assert_eq!(first["relatedIdName"], "Not at all");

    mock.assert_async().await;
}
