//! Test mcp server tool

use httpmock::{Method::GET, MockServer};
use rmcp::{handler::server::wrapper::Parameters, model::CallToolResult};
use serde_json::{Value, json};
use umls_client::{
    config::Config,
    core::aui::Aui,
    dto::{atom::AtomResponse, batch::Batch, source::SourceConcept},
};
use umls_http::reqwest::Client;
use umls_mcp::server::{
    AtomArgs, AtomInfoArgs, AtomParentsArgs, ConceptArgs, ConceptRelationArgs, SearchArgs,
    SourceAssertedParentArgs, SourceAssertedRelationArgs, UmlsServer, Wrapper,
};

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

#[tokio::test]
async fn fetch_atom_chilren_response() {
    let _ = env_logger::builder().is_test(true).try_init();

    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/AUI/A10134087/children")
                .header("ACCEPT", "application/json")
                .query_param("apiKey", "secret-test-key")
                .query_param("pageNumber", "1")
                .query_param("pageSize", "25");

            let body = include_str!("./fixtures/atom_children_page_1.json");
            let body = serde_json::from_str::<serde_json::Value>(body).unwrap();

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(body);
        })
        .await;

    let size = 25
        .try_into()
        .expect("Non zero value should be conver to NonZero<u64>.");
    let number = 1
        .try_into()
        .expect("Non zero value should be conver to NonZero<u64>.");
    let value = "A10134087"
        .parse::<Aui>()
        .expect("Valid AUI format should parse to Aui");
    let args = Batch::new(size, number, value);

    let result = server(&mock_server.base_url())
        .atom_children(Parameters(args))
        .await;

    let body = body(result);

    assert!(body.is_object());

    assert_eq!(body["pageSize"], 25);
    assert_eq!(body["pageNumber"], 1);
    assert_eq!(body["pageCount"], 5);
    assert!(body["result"].is_array());

    let array = body["result"]
        .as_array()
        .expect("Should return array when is_array is true");
    assert!(!array.is_empty());
    assert_eq!(array.len(), 25);

    let first = array
        .first()
        .expect("Should return first element from array size greater then 0");

    assert_eq!(first["ui"], "A10133642");
    assert_eq!(first["suppressible"], "false");
    assert_eq!(first["obsolete"], "false");
    assert_eq!(first["rootSource"], "HL7V3.0");
    assert_eq!(first["language"], "ENG");
    assert_eq!(first["name"], "CecostomyRoute");

    let last = array
        .last()
        .expect("Should return last element from array.");

    assert_eq!(last["ui"], "A10133781");
    assert_eq!(last["suppressible"], "false");
    assert_eq!(last["obsolete"], "false");
    assert_eq!(last["rootSource"], "HL7V3.0");
    assert_eq!(last["termType"], "PT");
    assert_eq!(last["language"], "ENG");
    assert_eq!(last["name"], "IntracisternalRoute");

    let object = array
        .get(10)
        .expect("Array of size 25 should contain element at index 10");

    assert_eq!(object["ui"], "A10133765");
    assert_eq!(object["suppressible"], "false");
    assert_eq!(object["obsolete"], "false");
    assert_eq!(object["rootSource"], "HL7V3.0");
    assert_eq!(object["termType"], "PT");
    assert_eq!(object["language"], "ENG");
    assert_eq!(object["name"], "InterameningealRoute");

    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_source_concept_children() {
    let _ = env_logger::builder().is_test(true).try_init();

    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/source/SNOMEDCT_US/9468002/children")
                .query_param("apiKey", "secret-test-key")
                .query_param("pageSize", 25.to_string())
                .query_param("pageNumber", 1.to_string());

            let body = include_str!("./fixtures/source_concept_children_page_1.json");
            let body = serde_json::from_str::<serde_json::Value>(body).unwrap();

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(body);
        })
        .await;

    let source = "SNOMEDCT_US"
        .parse()
        .expect("Non-empty string should be parse to DisplayName");
    let code = "9468002"
        .parse()
        .expect("Non-empty string should be parse to DisplayName");
    let source_concept = SourceConcept::new(source, code);

    let result = server(&mock_server.base_url())
        .source_asserted_concept_children(Parameters(source_concept))
        .await;
    let body = body(result);

    assert!(body.is_array());

    let objects = body
        .as_array()
        .expect("Should conver to vector when `is_array` is true");
    assert_eq!(objects.len(), 14);

    let first = objects
        .first()
        .expect("Non-empty objects should return at least first element");

    assert_eq!(first["ui"], "42818005");
    assert_eq!(first["suppressible"], false);
    assert_eq!(first["obsolete"], false);
    assert_eq!(first["rootSource"], "SNOMEDCT_US");
    assert_eq!(first["atomCount"], 6);
    assert_eq!(first["cVMemberCount"], 0);
    assert_eq!(first["name"], "Closed fracture of scaphoid bone of wrist");

    let last = objects
        .last()
        .expect("Non-empty list should return at least last element");

    assert_eq!(last["ui"], "208375001");
    assert_eq!(last["suppressible"], false);
    assert_eq!(last["obsolete"], false);
    assert_eq!(last["rootSource"], "SNOMEDCT_US");
    assert_eq!(last["atomCount"], 4);
    assert_eq!(last["cVMemberCount"], 0);
    assert_eq!(last["name"], "Closed fracture of multiple carpal bones");

    let element = objects
        .get(6)
        .expect("The list 14 elements should return element at index 6");

    assert_eq!(element["ui"], "37633006");
    assert_eq!(element["suppressible"], false);
    assert_eq!(element["obsolete"], false);
    assert_eq!(element["rootSource"], "SNOMEDCT_US");
    assert_eq!(element["atomCount"], 4);
    assert_eq!(element["cVMemberCount"], 0);
    assert_eq!(element["name"], "Closed fracture of lunate bone of wrist");

    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_source_concept_children_in_batches() {
    let _ = env_logger::builder().is_test(true).try_init();

    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/source/SNOMEDCT_US/9468002/children")
                .query_param("apiKey", "secret-test-key")
                .query_param("pageSize", 25.to_string())
                .query_param("pageNumber", 1.to_string());

            let body = include_str!("./fixtures/source_concept_children_page_1.json");
            let body = serde_json::from_str::<serde_json::Value>(body).unwrap();

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(body);
        })
        .await;

    let source = "SNOMEDCT_US"
        .parse()
        .expect("Non-empty string should be parse to DisplayName");
    let code = "9468002"
        .parse()
        .expect("Non-empty string should be parse to DisplayName");
    let value = SourceConcept::new(source, code);
    let size = 25
        .try_into()
        .expect("Non-zero value should be convert to `NonZero<u64>`");
    let number = 1
        .try_into()
        .expect("Non-zero value should be convert to `NonZero<u64>`");
    let batch = Batch::new(size, number, value);

    let result = server(&mock_server.base_url())
        .source_asserted_concept_children_in_batches(Parameters(batch))
        .await;
    let body = body(result);

    assert!(body.is_object());

    assert_eq!(body["pageSize"], 25);
    assert_eq!(body["pageNumber"], 1);
    assert_eq!(body["pageCount"], 1);
    assert!(body["result"].is_array());

    let body = body["result"].clone();

    let objects = body
        .as_array()
        .expect("Should conver to vector when `is_array` is true");
    assert_eq!(objects.len(), 14);

    let first = objects
        .first()
        .expect("Non-empty objects should return at least first element");

    assert_eq!(first["ui"], "42818005");
    assert_eq!(first["suppressible"], false);
    assert_eq!(first["obsolete"], false);
    assert_eq!(first["rootSource"], "SNOMEDCT_US");
    assert_eq!(first["atomCount"], 6);
    assert_eq!(first["cVMemberCount"], 0);
    assert_eq!(first["name"], "Closed fracture of scaphoid bone of wrist");

    let last = objects
        .last()
        .expect("Non-empty list should return at least last element");

    assert_eq!(last["ui"], "208375001");
    assert_eq!(last["suppressible"], false);
    assert_eq!(last["obsolete"], false);
    assert_eq!(last["rootSource"], "SNOMEDCT_US");
    assert_eq!(last["atomCount"], 4);
    assert_eq!(last["cVMemberCount"], 0);
    assert_eq!(last["name"], "Closed fracture of multiple carpal bones");

    let element = objects
        .get(6)
        .expect("The list 14 elements should return element at index 5");

    assert_eq!(element["ui"], "37633006");
    assert_eq!(element["suppressible"], false);
    assert_eq!(element["obsolete"], false);
    assert_eq!(element["rootSource"], "SNOMEDCT_US");
    assert_eq!(element["atomCount"], 4);
    assert_eq!(element["cVMemberCount"], 0);
    assert_eq!(element["name"], "Closed fracture of lunate bone of wrist");

    mock.assert_async().await;
}

#[tokio::test]
async fn fetches_atom_ancestors_for_aui() {
    let _ = env_logger::builder().is_test(true).try_init();
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/AUI/A10134087/ancestors")
                .header("ACCEPT", "application/json")
                .query_param("apiKey", "secret-test-key")
                .query_param("pageNumber", "1")
                .query_param("pageSize", "25");

            let body = include_str!("./fixtures/atom_ancestors_page_1.json");
            let json_body = serde_json::from_str::<serde_json::Value>(body)
                .expect("The valid JSON should be serialize to JSON value.");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_body);
        })
        .await;

    let aui = "A10134087"
        .parse::<Aui>()
        .expect("The valid AUI format should be converted to AUI.");

    let wrapper = Wrapper::new(aui);

    let result = server(&mock_server.base_url())
        .fetch_atom_ancestors_by_aui(Parameters(wrapper))
        .await;
    let body = body(result);

    assert!(body.is_object());

    assert_eq!(body["pageSize"], 25);
    assert_eq!(body["pageNumber"], 1);
    assert_eq!(body["pageCount"], 1);
    assert!(body["result"].is_array());

    let array = body["result"]
        .as_array()
        .expect("Should return array when is_array is true");
    assert!(!array.is_empty());
    assert_eq!(array.len(), 2);

    let first = array
        .first()
        .expect("Should return first element from array size greater then 0");

    assert_eq!(first["ui"], "A19720766");
    assert_eq!(first["suppressible"], "false");
    assert_eq!(first["obsolete"], "false");
    assert_eq!(first["rootSource"], "HL7V3.0");
    assert_eq!(first["language"], "ENG");
    assert_eq!(first["name"], "RouteOfAdministration");
    assert_eq!(first["termType"], "CSY");

    let last = array
        .last()
        .expect("Should return last element from array.");

    assert_eq!(last["ui"], "A8319021");
    assert_eq!(last["suppressible"], "false");
    assert_eq!(last["obsolete"], "false");
    assert_eq!(last["rootSource"], "SRC");
    assert_eq!(last["termType"], "RHT");
    assert_eq!(last["language"], "ENG");
    assert_eq!(last["name"], "HL7 Version 3.0");

    mock.assert_async().await;
}

#[tokio::test]
async fn fetches_atom_ancestors_for_batch() {
    let _ = env_logger::builder().is_test(true).try_init();
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/AUI/A10134087/ancestors")
                .header("ACCEPT", "application/json")
                .query_param("apiKey", "secret-test-key")
                .query_param("pageNumber", "1")
                .query_param("pageSize", "25");

            let body = include_str!("./fixtures/atom_ancestors_page_1.json");
            let json_body = serde_json::from_str::<serde_json::Value>(body)
                .expect("The valid JSON should be serialize to JSON value.");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_body);
        })
        .await;

    let aui = "A10134087"
        .parse()
        .expect("The valid AUI format should be converted to AUI.");

    let size = 25
        .try_into()
        .expect("The non-zero u64 value should be converted to NonZero object.");
    let number = 1
        .try_into()
        .expect("The non-zero u64 value should be converted to NonZero object.");
    let batch = Batch::new(size, number, aui);

    let result = server(&mock_server.base_url())
        .fetch_atom_ancestors_by_batch(Parameters(batch))
        .await;
    let body = body(result);

    assert!(body.is_object());

    assert_eq!(body["pageSize"], 25);
    assert_eq!(body["pageNumber"], 1);
    assert_eq!(body["pageCount"], 1);
    assert!(body["result"].is_array());

    let array = body["result"]
        .as_array()
        .expect("Should return array when is_array is true");
    assert!(!array.is_empty());
    assert_eq!(array.len(), 2);

    let first = array
        .first()
        .expect("Should return first element from array size greater then 0");

    assert_eq!(first["ui"], "A19720766");
    assert_eq!(first["suppressible"], "false");
    assert_eq!(first["obsolete"], "false");
    assert_eq!(first["rootSource"], "HL7V3.0");
    assert_eq!(first["language"], "ENG");
    assert_eq!(first["name"], "RouteOfAdministration");
    assert_eq!(first["termType"], "CSY");

    let last = array
        .last()
        .expect("Should return last element from array.");

    assert_eq!(last["ui"], "A8319021");
    assert_eq!(last["suppressible"], "false");
    assert_eq!(last["obsolete"], "false");
    assert_eq!(last["rootSource"], "SRC");
    assert_eq!(last["termType"], "RHT");
    assert_eq!(last["language"], "ENG");
    assert_eq!(last["name"], "HL7 Version 3.0");

    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_source_asserted_concept_ancestors_using_source_concept() {
    let _ = env_logger::builder().is_test(true).try_init();

    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/source/SNOMEDCT_US/9468002/ancestors")
                .query_param("apiKey", "secret-test-key")
                .query_param("pageSize", "25")
                .query_param("pageNumber", "1");

            let body = include_str!("./fixtures/snomedct_us_source_concept_ancestors.json");
            let json_value = serde_json::from_str::<serde_json::Value>(body)
                .expect("Value JSON should be deserialized to JSON Value object");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let source = "SNOMEDCT_US"
        .parse()
        .expect("Non-empty string should be parse to `DisplayName`");
    let code = "9468002"
        .parse()
        .expect("Non-empty string should be parse to `DisplayName`");
    let source_concept = SourceConcept::new(source, code);

    let object = server(&mock_server.base_url())
        .fetch_source_asserted_concept_ancestors(Parameters(source_concept))
        .await;

    let body = body(object);
    assert!(body.is_object());

    assert_eq!(body["pageSize"], 25);
    assert_eq!(body["pageNumber"], 1);
    assert_eq!(body["pageCount"], 2);
    assert!(body["result"].is_array());

    let array = body["result"]
        .as_array()
        .expect("Should return array when is_array is true");
    assert!(!array.is_empty());
    assert_eq!(array.len(), 25);

    let first = array
        .first()
        .expect("Should return first element non-empty array");

    assert_eq!(first["ui"], "423125000");
    assert_eq!(first["suppressible"], false);
    assert_eq!(first["obsolete"], false);
    assert_eq!(first["rootSource"], "SNOMEDCT_US");
    assert_eq!(first["atomCount"], 3);
    assert_eq!(first["cVMemberCount"], 0);
    assert_eq!(
        first["children"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/children"
    );
    assert_eq!(
        first["relations"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/relations"
    );
    assert_eq!(first["name"], "Closed fracture");

    let last = array
        .last()
        .expect("Should return last element non-empty array");

    assert_eq!(last["ui"], "1303397005");
    assert_eq!(last["suppressible"], false);
    assert_eq!(first["obsolete"], false);
    assert_eq!(last["rootSource"], "SNOMEDCT_US");
    assert_eq!(last["atomCount"], 2);
    assert_eq!(last["cVMemberCount"], 0);
    assert_eq!(
        last["children"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/children"
    );
    assert_eq!(
        last["relations"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/relations"
    );
    assert_eq!(last["name"], "Fracture of bone of wrist region");

    let object = array
        .get(1)
        .expect("Should return object element non-empty array");

    assert_eq!(object["ui"], "64572001");
    assert_eq!(object["suppressible"], false);
    assert_eq!(first["obsolete"], false);
    assert_eq!(object["rootSource"], "SNOMEDCT_US");
    assert_eq!(object["atomCount"], 15);
    assert_eq!(object["cVMemberCount"], 0);
    assert_eq!(
        object["children"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/children"
    );
    assert_eq!(
        object["relations"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/relations"
    );
    assert_eq!(object["name"], "Disease");

    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_source_asserted_concept_ancestors_using_batch() {
    _ = env_logger::builder().is_test(true).try_init();
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/source/SNOMEDCT_US/9468002/ancestors")
                .query_param("apiKey", "secret-test-key")
                .query_param("pageSize", "25")
                .query_param("pageNumber", "1");

            let body = include_str!("./fixtures/snomedct_us_source_concept_ancestors.json");
            let json_body = serde_json::from_str::<serde_json::Value>(body)
                .expect("The valid JSON should be deserialize to JSON value");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_body);
        })
        .await;

    let source = "SNOMEDCT_US"
        .parse()
        .expect("Non-empty string should be parse to `DisplayName`");
    let code = "9468002"
        .parse()
        .expect("Non-empty string should be parse to `DisplayName`");
    let source_concept = SourceConcept::new(source, code);
    let size = 25
        .try_into()
        .expect("Non zero u64 value should be converted to NonZero");
    let number = 1
        .try_into()
        .expect("Non zero u64 value should be converted to NonZero");
    let batch = Batch::new(size, number, source_concept);

    let result = server(&mock_server.base_url())
        .fetch_source_asserted_concept_ancestors_in_batch(Parameters(batch))
        .await;

    let body = body(result);

    assert!(body.is_object());

    assert_eq!(body["pageSize"], 25);
    assert_eq!(body["pageNumber"], 1);
    assert_eq!(body["pageCount"], 2);
    assert!(body["result"].is_array());

    let array = body["result"]
        .as_array()
        .expect("Should return array when is_array is true");
    assert!(!array.is_empty());
    assert_eq!(array.len(), 25);

    let first = array
        .first()
        .expect("Should return first element non-empty array");

    assert_eq!(first["ui"], "423125000");
    assert_eq!(first["suppressible"], false);
    assert_eq!(first["obsolete"], false);
    assert_eq!(first["rootSource"], "SNOMEDCT_US");
    assert_eq!(first["atomCount"], 3);
    assert_eq!(first["cVMemberCount"], 0);
    assert_eq!(
        first["children"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/children"
    );
    assert_eq!(
        first["relations"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/relations"
    );
    assert_eq!(first["name"], "Closed fracture");

    let last = array
        .last()
        .expect("Should return last element non-empty array");

    assert_eq!(last["ui"], "1303397005");
    assert_eq!(last["suppressible"], false);
    assert_eq!(first["obsolete"], false);
    assert_eq!(last["rootSource"], "SNOMEDCT_US");
    assert_eq!(last["atomCount"], 2);
    assert_eq!(last["cVMemberCount"], 0);
    assert_eq!(
        last["children"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/children"
    );
    assert_eq!(
        last["relations"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/relations"
    );
    assert_eq!(last["name"], "Fracture of bone of wrist region");

    let object = array
        .get(1)
        .expect("Should return object element non-empty array");

    assert_eq!(object["ui"], "64572001");
    assert_eq!(object["suppressible"], false);
    assert_eq!(first["obsolete"], false);
    assert_eq!(object["rootSource"], "SNOMEDCT_US");
    assert_eq!(object["atomCount"], 15);
    assert_eq!(object["cVMemberCount"], 0);
    assert_eq!(
        object["children"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/children"
    );
    assert_eq!(
        object["relations"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/relations"
    );
    assert_eq!(object["name"], "Disease");

    mock.assert_async().await;
}

#[tokio::test]
async fn search_preserves_prefix_and_returns_page_metadata() {
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/rest/search/current")
                    .query_param("apiKey", "secret-test-key")
                    .query_param("string", "cough")
                    .query_param("pageNumber", "2")
                    .query_param("pageSize", "1");
                then.status(200)
                    .header("CONTENT-TYPE", "application/json")
                    .json_body(json!({"pageNumber": 2, "pageSize": 1,
                "result": {"classType": "searchResults", "recCount": 3, "results": [{"ui": "C0010200", "name": "Cough",
                "rootSource": "SNOMEDCT_US", "semanticTypes": ["Sign or Symptom"], "uri": "https://example.com/concept"}]}}));
            })
            .await;
    let result = server(&format!("{}/rest", mock_server.base_url()))
        .search_concepts(Parameters(SearchArgs {
            query: "cough".into(),
            page: Some(2),
            page_size: Some(1),
        }))
        .await;
    let value = body(result);
    assert_eq!(value["results"][0]["cui"], "C0010200");
    assert_eq!(value["page"], 2);
    assert_eq!(value["page_count"], 3);
    assert_eq!(value["has_next"], true);
    mock.assert_async().await;
}

#[tokio::test]
async fn invalid_inputs_do_not_reach_upstream() {
    let server = server("http://127.0.0.1:1/rest");
    for (page, page_size) in [(Some(0), None), (None, Some(0)), (None, Some(101))] {
        let result = server
            .search_concepts(Parameters(SearchArgs {
                query: "cough".into(),
                page,
                page_size,
            }))
            .await;
        assert_eq!(result.is_error, Some(true));
    }
    let result = server
        .get_concept(Parameters(ConceptArgs {
            cui: "invalid".into(),
        }))
        .await;
    assert_eq!(result.is_error, Some(true));
}

#[tokio::test]
async fn mcp_handshake_discovers_tools_and_routes_validation_errors() {
    use rmcp::{ServiceExt, model::CallToolRequestParams};
    let (client_io, server_io) = tokio::io::duplex(65536);
    let task = tokio::spawn(async move {
        server("http://127.0.0.1:1/rest")
            .serve(server_io)
            .await
            .unwrap()
    });
    let client = ().serve(client_io).await.unwrap();
    let server = task.await.unwrap();
    let tools = client.list_all_tools().await.unwrap();
    let names: Vec<_> = tools.iter().map(|tool| tool.name.as_ref()).collect();
    for name in ["search_concepts", "get_concept", "get_concept_atoms"] {
        assert!(names.contains(&name));
    }
    let response = client
        .call_tool(
            CallToolRequestParams::new("get_concept")
                .with_arguments(json!({"cui": "invalid"}).as_object().unwrap().clone()),
        )
        .await
        .unwrap();
    assert_eq!(response.is_error, Some(true));
    client.cancel().await.unwrap();
    server.cancel().await.unwrap();
}

#[tokio::test]
async fn atoms_return_source_terms_and_page_count() {
    let mock_server = MockServer::start_async().await;
    let mock = mock_server.mock_async(|when, then| {
            when.method(GET).path("/rest/content/current/CUI/C0010200/atoms")
                .header("ACCEPT", "application/json")
                .query_param("pageSize", "1");
            then.status(200).header("CONTENT-TYPE", "application/json").json_body(json!({"pageNumber": 1, "pageSize": 1, "pageCount": 2,
                "result": [{"ui": "A1234567", "name": "Cough", "rootSource": "MSH",
                    "termType": "MH", "language": "ENG", "obsolete": "false", "suppressible": "false", "ancestors": "NONE"}]}));
        }).await;
    let result = server(&format!("{}/rest", mock_server.base_url()))
        .get_concept_atoms(Parameters(AtomArgs {
            cui: "C0010200".into(),
            page: None,
            page_size: Some(1),
        }))
        .await;
    let value = body(result);
    assert_eq!(value["results"][0]["root_source"], "MSH");
    assert_eq!(value["page_count"], 2);
    assert_eq!(value["has_next"], true);
    mock.assert_async().await;
}

#[tokio::test]
async fn concept_details_use_configured_release() {
    let mock_server = MockServer::start_async().await;
    let mock = mock_server.mock_async(|when, then| {
            when.method(GET).header("ACCEPT", "application/json").path("/rest/content/2024AB/CUI/C0010200");
            then.status(200).header("CONTENT-TYPE", "application/json").json_body(json!({"pageSize": 25, "pageNumber": 1, "pageCount": 1, "result": {
                "classType": "Concept", "ui": "C0010200", "name": "Cough",
                "suppressible": false, "status": "R", "dateAdded": "01-01-1990",
                "majorRevisionDate": "01-01-2024", "semanticTypes": [{"name": "Sign or Symptom", "uri": "NONE"}],
                "atomCount": 2, "attributeCount": 0, "cvMemberCount": 0, "relationCount": 1,
                "atoms": format!("{}/content/current/CUI/C0155502/atoms", mock_server.base_url()), "definitions": "NONE", "relations": "NONE", "defaultPreferredAtom": format!("{}/content/current/CUI/C0155502/atoms/preferred", mock_server.base_url())
            }}));
        }).await;
    let config = Config::builder("secret-test-key")
        .try_version("2024AB")
        .unwrap()
        .base_url(format!("{}/rest", mock_server.base_url()).parse().unwrap())
        .build()
        .unwrap();
    let server = UmlsServer::new(config, Client::default());
    let value = body(
        server
            .get_concept(Parameters(ConceptArgs {
                cui: "C0010200".into(),
            }))
            .await,
    );
    assert_eq!(value["name"], "Cough");
    assert_eq!(value["semantic_types"][0], "Sign or Symptom");
    assert_eq!(value["version"], "2024AB");
    mock.assert_async().await;
}

#[tokio::test]
async fn upstream_errors_do_not_expose_credentials() {
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method(GET).path("/rest/content/current/CUI/C0010200");
            then.status(401).body("secret-test-key");
        })
        .await;
    let result = server(&format!("{}/rest", mock_server.base_url()))
        .get_concept(Parameters(ConceptArgs {
            cui: "C0010200".into(),
        }))
        .await;
    assert_eq!(result.is_error, Some(true));
    assert!(
        !serde_json::to_string(&result)
            .unwrap()
            .contains("secret-test-key")
    );
    mock.assert_async().await;
}

#[tokio::test]
async fn returns_atom_information() {
    let mock_server = MockServer::start_async().await;

    let mock = mock_server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/content/current/AUI/A8345234")
                    .header("ACCEPT", "application/json")
                .query_param_exists("apiKey");
            then.status(200)
                    .header("CONTENT-TYPE", "application/json")
            .json_body(json!({
                "pageSize": 25,
                "pageNumber": 1,
                "pageCount": 1,
                "result": {
                    "classType": "Atom",
                    "ui": "A8345234",
                    "sourceDescriptor": "https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/ICD9CM/386.11",
                    "sourceConcept": "NONE",
                    "concept": "https://uts-ws.nlm.nih.gov/rest/content/2026AA/CUI/C0155502",
                    "suppressible": "false",
                    "obsolete": "false",
                    "rootSource": "ICD9CM",
                    "termType": "PT",
                    "code": "https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/ICD9CM/386.11",
                    "language": "ENG",
                    "name": "Benign paroxysmal positional vertigo",
                    "ancestors": "NONE",
                    "descendants": "NONE",
                    "attributes": "NONE",
                    "relations": "https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A8345234/relations",
                    "children": "NONE",
                    "parents": "NONE"
                }
            }));
        })
        .await;

    let result = server(&mock_server.base_url())
        .get_atom_info(Parameters(AtomInfoArgs {
            aui: "A8345234".into(),
        }))
        .await;

    assert!(!result.is_error.unwrap_or(false));
    let response =
        serde_json::from_str::<AtomResponse>(&result.content[0].as_text().unwrap().text).unwrap();

    assert_eq!(response.ui.as_str(), "A8345234");
    assert_eq!(
        response.name.as_str(),
        "Benign paroxysmal positional vertigo"
    );
    assert_eq!(response.language.as_str(), "ENG");
    assert_eq!(response.term_type.as_str(), "PT");
    assert_eq!(response.root_source.as_str(), "ICD9CM");
    assert!(!response.suppressible);
    assert!(!response.obsolete);

    mock.assert_async().await;
}

#[tokio::test]
async fn return_concept_relations() -> Result<(), Box<dyn std::error::Error>> {
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/content/current/CUI/C0010200/relations")
                    .header("ACCEPT", "application/json")
                    .query_param_exists("apiKey")
                    .query_param("pageNumber", "1")
                    .query_param("pageSize", "25");
                then.status(200).header("CONTENT-TYPE", "application/json").json_body(json!({
                    "pageSize": 25,
                    "pageNumber": 1,
                    "pageCount": 74,
                    "result": [
                        {
                            "ui": "R117544592",
                            "suppressible": false,
                            "sourceUi": "NONE",
                            "obsolete": false,
                            "sourceOriginated": false,
                            "rootSource": "MEDCIN",
                            "groupId": "NONE",
                            "attributeCount": 0,
                            "classType": "AtomClusterRelation",
                            "relatedFromId": "https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/MEDCIN/247",
                            "relatedFromIdName": "cough",
                            "relationLabel": "PAR",
                            "additionalRelationLabel": "inverse_isa",
                            "relatedId": "https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/MEDCIN/1512",
                            "relatedIdName": "cough causes awakening from sleep"
                        },
                    ]
                }));
            })
            .await;

    let result = server(&mock_server.base_url())
        .get_concept_relations(Parameters(ConceptRelationArgs {
            cui: "C0010200".into(),
            relation_labels: Vec::new(),
            additional_relation_labels: Vec::new(),
            include_obsolete: false,
            include_suppressible: false,
            source_vocabularies: Vec::new(),
            page_number: Some(1),
            page_size: Some(25),
        }))
        .await;

    assert!(!result.is_error.unwrap_or(false));
    let text = result.content[0].as_text().unwrap().text.clone();
    println!("{}", text.as_str());
    _ = serde_json::to_value(text)?;

    mock.assert_async().await;

    Ok(())
}

#[tokio::test]
async fn return_atom_parents() -> Result<(), Box<dyn std::error::Error>> {
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/content/current/AUI/A10134087/parents")
                    .header("ACCEPT", "application/json")
                    .query_param_exists("apiKey");

                then.status(200).header("CONTENT-TYPE", "application/json").json_body(json!({"pageSize":25,"pageNumber":1,"result":[{"classType":"Atom","ui":"A19720766","sourceDescriptor":"NONE","sourceConcept":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/HL7V3.0/2.16.840.1.113883.5.112","concept":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/CUI/C0013153","suppressible":"false","obsolete":"false","rootSource":"HL7V3.0","termType":"CSY","code":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/HL7V3.0-V-HL7V3.0/RouteOfAdministration","language":"ENG","name":"RouteOfAdministration","ancestors":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A19720766/ancestors","descendants":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A19720766/descendants","attributes":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A19720766/attributes","relations":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A19720766/relations","children":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A19720766/children","parents":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A19720766/parents"}],"pageCount":1}));
            })
            .await;

    let base_url = mock_server.base_url();

    let result = server(&base_url)
        .get_atom_parents(Parameters(AtomParentsArgs {
            aui: "A10134087".to_string(),
            page_number: Some(1),
            page_size: Some(25),
        }))
        .await;

    assert!(!result.is_error.unwrap_or(false));
    let text = result.content[0].as_text().unwrap().text.clone();
    println!("{}", text.as_str());
    _ = serde_json::from_str::<Vec<AtomResponse>>(&text).unwrap();

    mock.assert_async().await;

    Ok(())
}

#[tokio::test]
async fn return_source_asserted_atom_concepts() -> Result<(), Box<dyn std::error::Error>> {
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/content/current/source/SNOMEDCT_US/9468002/parents")
                    .query_param_exists("apiKey")
                    .query_param("pageSize", "1")
                    .query_param("pageNumber", "1");

                then.status(200)
                    .header("CONTENT-TYPE", "application/json")
                    .json_body(json!({"pageSize":1,"pageNumber":1,"result":[{"classType":"SourceAtomCluster","ui":"82065001","suppressible":false,"obsolete":false,"rootSource":"SNOMEDCT_US","atomCount":7,"cVMemberCount":0,"attributes":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/attributes","atoms":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/atoms","ancestors":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/ancestors","parents":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/parents","children":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/children","descendants":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/descendants","relations":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/relations","definitions":"NONE","concepts":"https://uts-ws.nlm.nih.gov/rest/search/2026AA?string=82065001&sabs=SNOMEDCT_US&searchType=exact&inputType=sourceUi","defaultPreferredAtom":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/atoms/preferred","name":"Fracture of carpal bone"}],"pageCount":2}));
            })
            .await;

    let result = server(&mock_server.base_url())
        .get_source_asserted_concept_parents(Parameters(SourceAssertedParentArgs {
            source_vocabulary: "SNOMEDCT_US".into(),
            code: "9468002".into(),
            page_number: Some(1),
            page_size: Some(1),
        }))
        .await;

    let body = body(result);

    assert!(body.is_array());
    let array = body.as_array().unwrap();
    let first = array.first().unwrap();
    assert!(first.is_object());
    assert_eq!(first["ui"], "82065001");
    assert_eq!(first["name"], "Fracture of carpal bone");
    assert!(!first["suppressible"].as_bool().unwrap());
    assert!(!first["obsolete"].as_bool().unwrap());
    assert_eq!(first["rootSource"], "SNOMEDCT_US");
    assert_eq!(first["atomCount"].as_u64().unwrap(), 7);
    assert_eq!(first["cVMemberCount"].as_u64().unwrap(), 0);

    mock.assert_async().await;
    Ok(())
}
