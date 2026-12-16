//! Test mcp server tool

use httpmock::MockServer;
use rmcp::{handler::server::wrapper::Parameters, model::CallToolResult};
use serde_json::Value;
use umls_client::{
    config::Config,
    core::aui::Aui,
    dto::{batch::Batch, source::SourceConcept},
};
use umls_mcp::server::{SourceAssertedRelationArgs, UmlsServer, Wrapper};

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
    // assert_eq!(first["cvMemberCount"], 0);
    assert_eq!(
        first["attributes"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/attributes"
    );
    assert_eq!(
        first["atoms"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/atoms"
    );
    assert_eq!(
        first["ancestors"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/ancestors"
    );
    assert_eq!(
        first["parents"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/parents"
    );
    assert_eq!(
        first["children"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/children"
    );
    assert_eq!(
        first["descendants"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/descendants"
    );
    assert_eq!(
        first["relations"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/relations"
    );
    assert_eq!(first["definitions"], "NONE");
    assert_eq!(
        first["concepts"],
        "https://uts-ws.nlm.nih.gov/rest/search/2026AB?string=423125000&sabs=SNOMEDCT_US&searchType=exact&inputType=sourceUi"
    );
    assert_eq!(
        first["defaultPreferredAtom"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/atoms/preferred"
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
    // assert_eq!(last["cVMemberCount"], 0);
    assert_eq!(
        last["attributes"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/attributes"
    );
    assert_eq!(
        last["atoms"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/atoms"
    );
    assert_eq!(
        last["ancestors"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/ancestors"
    );
    assert_eq!(
        last["parents"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/parents"
    );
    assert_eq!(
        last["children"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/children"
    );
    assert_eq!(
        last["descendants"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/descendants"
    );
    assert_eq!(
        last["relations"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/relations"
    );
    assert_eq!(last["definitions"], "NONE");
    assert_eq!(
        last["concepts"],
        "https://uts-ws.nlm.nih.gov/rest/search/2026AB?string=1303397005&sabs=SNOMEDCT_US&searchType=exact&inputType=sourceUi"
    );
    assert_eq!(
        last["defaultPreferredAtom"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/atoms/preferred"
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
    // assert_eq!(object["cVMemberCount"], 0);
    assert_eq!(
        object["attributes"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/attributes"
    );
    assert_eq!(
        object["atoms"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/atoms"
    );
    assert_eq!(
        object["ancestors"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/ancestors"
    );
    assert_eq!(
        object["parents"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/parents"
    );
    assert_eq!(
        object["children"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/children"
    );
    assert_eq!(
        object["descendants"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/descendants"
    );
    assert_eq!(
        object["relations"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/relations"
    );
    assert_eq!(object["definitions"], "NONE");
    assert_eq!(
        object["concepts"],
        "https://uts-ws.nlm.nih.gov/rest/search/2026AB?string=64572001&sabs=SNOMEDCT_US&searchType=exact&inputType=sourceUi"
    );
    assert_eq!(
        object["defaultPreferredAtom"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/atoms/preferred"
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
    // assert_eq!(first["cvMemberCount"], 0);
    assert_eq!(
        first["attributes"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/attributes"
    );
    assert_eq!(
        first["atoms"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/atoms"
    );
    assert_eq!(
        first["ancestors"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/ancestors"
    );
    assert_eq!(
        first["parents"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/parents"
    );
    assert_eq!(
        first["children"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/children"
    );
    assert_eq!(
        first["descendants"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/descendants"
    );
    assert_eq!(
        first["relations"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/relations"
    );
    assert_eq!(first["definitions"], "NONE");
    assert_eq!(
        first["concepts"],
        "https://uts-ws.nlm.nih.gov/rest/search/2026AB?string=423125000&sabs=SNOMEDCT_US&searchType=exact&inputType=sourceUi"
    );
    assert_eq!(
        first["defaultPreferredAtom"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/atoms/preferred"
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
    // assert_eq!(last["cVMemberCount"], 0);
    assert_eq!(
        last["attributes"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/attributes"
    );
    assert_eq!(
        last["atoms"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/atoms"
    );
    assert_eq!(
        last["ancestors"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/ancestors"
    );
    assert_eq!(
        last["parents"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/parents"
    );
    assert_eq!(
        last["children"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/children"
    );
    assert_eq!(
        last["descendants"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/descendants"
    );
    assert_eq!(
        last["relations"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/relations"
    );
    assert_eq!(last["definitions"], "NONE");
    assert_eq!(
        last["concepts"],
        "https://uts-ws.nlm.nih.gov/rest/search/2026AB?string=1303397005&sabs=SNOMEDCT_US&searchType=exact&inputType=sourceUi"
    );
    assert_eq!(
        last["defaultPreferredAtom"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/atoms/preferred"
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
    // assert_eq!(object["cVMemberCount"], 0);
    assert_eq!(
        object["attributes"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/attributes"
    );
    assert_eq!(
        object["atoms"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/atoms"
    );
    assert_eq!(
        object["ancestors"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/ancestors"
    );
    assert_eq!(
        object["parents"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/parents"
    );
    assert_eq!(
        object["children"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/children"
    );
    assert_eq!(
        object["descendants"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/descendants"
    );
    assert_eq!(
        object["relations"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/relations"
    );
    assert_eq!(object["definitions"], "NONE");
    assert_eq!(
        object["concepts"],
        "https://uts-ws.nlm.nih.gov/rest/search/2026AB?string=64572001&sabs=SNOMEDCT_US&searchType=exact&inputType=sourceUi"
    );
    assert_eq!(
        object["defaultPreferredAtom"],
        "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/atoms/preferred"
    );
    assert_eq!(object["name"], "Disease");

    mock.assert_async().await;
}
