//! Integration tests for children api's.

#![cfg(feature = "reqwest")]

use httpmock::MockServer;
use umls_client::{
    children::{self, Children},
    config,
    core::aui::Aui,
    dto::{batch::Batch, source::SourceConcept},
    types,
};
use umls_http::reqwest::ClientError;
use url::Url;

fn url_from_str(url: &str) -> url::Url {
    url.parse()
        .expect("The HTTP url should be parsed into `url::Url`.")
}

fn umls_config(base_url: &str) -> config::Config {
    let base_url = url_from_str(base_url);

    config::Config::builder("some_api_key")
        .base_url(base_url)
        .build()
        .expect("Value api key and base url should build valid UMLS configuration")
}

#[tokio::test]
async fn fetch_atom_children_using_batch_aui() {
    let _ = env_logger::builder().is_test(true).try_init();
    let mock_server = MockServer::start_async().await;
    let mock_1 = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/AUI/A10134087/children")
                .header("ACCEPT", "application/json")
                .query_param("apiKey", "some_api_key")
                .query_param("pageNumber", "1")
                .query_param("pageSize", "25");

            let str = include_str!("./fixtures/atom_children_page_1.json");
            let json_value = serde_json::from_str::<serde_json::Value>(str)
                .expect("The valid JSON string should be deserialized to value.");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let mock_2 = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/AUI/A10134087/children")
                .header("ACCEPT", "application/json")
                .query_param("apiKey", "some_api_key")
                .query_param("pageNumber", "2")
                .query_param("pageSize", "25");

            let str = include_str!("./fixtures/atom_children_page_2.json");
            let json_value = serde_json::from_str::<serde_json::Value>(str)
                .expect("The valid JSON string should be deserialized to value.");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let umls_config = umls_config(&mock_server.base_url());
    let client = umls_http::reqwest::Client::default();

    let aui = "A10134087"
        .parse::<Aui>()
        .expect("The value AUI format string should be able to parse to Aui");
    let size = 25
        .try_into()
        .expect("The non-zero size should be able to convert to NonZerou64");
    let number = 1
        .try_into()
        .expect("The non-zero size should be able to convert to NonZerou64");
    let batch = Batch::new(size, number, aui);

    let object = Children::<_, types::Atom, _>::new(batch)
        .with_client(client)
        .fetch(&umls_config)
        .await
        .expect("The valid UMLS configuration and value should be able to fetch atom children.");

    let page = object.into_page();

    assert!(page.has_next());
    assert!(!page.has_previous());
    assert_eq!(page.size().get(), 25);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().get(), 5);

    let content = page.content();
    let list = content.list();

    assert!(!list.is_empty());
    assert_eq!(list.len(), 25);

    let first = list
        .first()
        .expect("The non-empty list should return first object.");

    assert_eq!(first.ui.as_str(), "A10133642");
    assert!(!first.suppressible);
    assert!(!first.obsolete);
    assert_eq!(first.root_source.as_str(), "HL7V3.0");
    assert_eq!(first.term_type.as_str(), "PT");
    assert_eq!(first.language.as_str(), "ENG");
    assert_eq!(first.name.as_str(), "CecostomyRoute");

    let last = list
        .last()
        .expect("The non-empty list should return last object");

    assert_eq!(last.ui.as_str(), "A10133781");
    assert!(!last.suppressible);
    assert!(!last.obsolete);
    assert_eq!(last.root_source.as_str(), "HL7V3.0");
    assert_eq!(last.term_type.as_str(), "PT");
    assert_eq!(last.language.as_str(), "ENG");
    assert_eq!(last.name.as_str(), "IntracisternalRoute");

    let object = list
        .get(15)
        .expect("The list with length 25 should return object at index 15");

    assert_eq!(object.ui.as_str(), "A10133772");
    assert!(!object.suppressible);
    assert!(!object.obsolete);
    assert_eq!(object.root_source.as_str(), "HL7V3.0");
    assert_eq!(object.term_type.as_str(), "PT");
    assert_eq!(object.language.as_str(), "ENG");
    assert_eq!(object.name.as_str(), "IntrabronchialRoute");

    let object = page
        .next()
        .expect("Should return children object when there is a next page")
        .fetch(&umls_config)
        .await
        .expect("The valid UMLS configuration and value should be able to fetch atom children.");

    let page = object.into_page();

    assert!(page.has_next());
    assert!(page.has_previous());
    assert_eq!(page.size().get(), 25);
    assert_eq!(page.number().get(), 2);
    assert_eq!(page.count().get(), 5);

    let content = page.content();
    let list = content.list();

    assert!(!list.is_empty());
    assert_eq!(list.len(), 25);

    let first = list
        .first()
        .expect("The non-empty list should return first object.");

    assert_eq!(first.ui.as_str(), "A10133782");
    assert!(!first.suppressible);
    assert!(!first.obsolete);
    assert_eq!(first.root_source.as_str(), "HL7V3.0");
    assert_eq!(first.term_type.as_str(), "PT");
    assert_eq!(first.language.as_str(), "ENG");
    assert_eq!(first.name.as_str(), "IntracornealRoute");

    let last = list
        .last()
        .expect("The non-empty list should return last object");

    assert_eq!(last.ui.as_str(), "A10133806");
    assert!(!last.suppressible);
    assert!(!last.obsolete);
    assert_eq!(last.root_source.as_str(), "HL7V3.0");
    assert_eq!(last.term_type.as_str(), "PT");
    assert_eq!(last.language.as_str(), "ENG");
    assert_eq!(last.name.as_str(), "IntrapleuralRoute");

    let object = list
        .get(15)
        .expect("The list with length 25 should return object at index 15");

    assert_eq!(object.ui.as_str(), "A10133797");
    assert!(!object.suppressible);
    assert!(!object.obsolete);
    assert_eq!(object.root_source.as_str(), "HL7V3.0");
    assert_eq!(object.term_type.as_str(), "PT");
    assert_eq!(object.language.as_str(), "ENG");
    assert_eq!(object.name.as_str(), "IntraluminalRoute");

    let object = page
        .previous()
        .expect("There should be previous page when it's second page.")
        .fetch(&umls_config)
        .await
        .expect("The valid UMLS configuration and value should be able to fetch atom children.");

    let page = object.into_page();

    assert!(page.has_next());
    assert!(!page.has_previous());
    assert_eq!(page.size().get(), 25);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().get(), 5);

    let content = page.content();
    let list = content.list();

    assert!(!list.is_empty());
    assert_eq!(list.len(), 25);

    let first = list
        .first()
        .expect("The non-empty list should return first object.");

    assert_eq!(first.ui.as_str(), "A10133642");
    assert!(!first.suppressible);
    assert!(!first.obsolete);
    assert_eq!(first.root_source.as_str(), "HL7V3.0");
    assert_eq!(first.term_type.as_str(), "PT");
    assert_eq!(first.language.as_str(), "ENG");
    assert_eq!(first.name.as_str(), "CecostomyRoute");

    let last = list
        .last()
        .expect("The non-empty list should return last object");

    assert_eq!(last.ui.as_str(), "A10133781");
    assert!(!last.suppressible);
    assert!(!last.obsolete);
    assert_eq!(last.root_source.as_str(), "HL7V3.0");
    assert_eq!(last.term_type.as_str(), "PT");
    assert_eq!(last.language.as_str(), "ENG");
    assert_eq!(last.name.as_str(), "IntracisternalRoute");

    let object = list
        .get(15)
        .expect("The list with length 25 should return object at index 15");

    assert_eq!(object.ui.as_str(), "A10133772");
    assert!(!object.suppressible);
    assert!(!object.obsolete);
    assert_eq!(object.root_source.as_str(), "HL7V3.0");
    assert_eq!(object.term_type.as_str(), "PT");
    assert_eq!(object.language.as_str(), "ENG");
    assert_eq!(object.name.as_str(), "IntrabronchialRoute");

    mock_1.assert_calls_async(2).await;
    mock_2.assert_async().await;
}

#[tokio::test]
async fn rejects_atom_child_on_invalid_api_key() {
    let _ = env_logger::builder().is_test(true).try_init();

    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/AUI/A10134087/children")
                .query_param("apiKey", "some_api_key");

            let str = include_str!("./fixtures/atom_children_invalid_api_key.json");
            let json_value = serde_json::from_str::<serde_json::Value>(str)
                .expect("Valid JSON should be converted to serde json value.");

            then.status(401)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let umls_config = umls_config(&mock_server.base_url());
    let client = umls_http::reqwest::Client::default();

    let url = mock_server
        .base_url()
        .parse::<Url>()
        .expect("Valid HTTP url string should be parse to Url.")
        .join("/content/current/AUI/A10134087/children")
        .expect("Valid path should be join to the url.");

    let result = Children::<_, types::Atom, _>::new(url)
        .with_client(client)
        .fetch(&umls_config)
        .await;

    assert!(matches!(
        result,
        Err(children::Error::Client(ClientError::Unauthorized(_)))
    ));

    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_atom_children_using_url() {
    let _ = env_logger::builder().is_test(true).try_init();
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/AUI/A10134087/children")
                .header("ACCEPT", "application/json")
                .query_param("apiKey", "some_api_key");

            let str = include_str!("./fixtures/atom_children_page_1.json");
            let json_value = serde_json::from_str::<serde_json::Value>(str)
                .expect("The valid JSON string should be deserialized to value.");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let umls_config = umls_config(&mock_server.base_url());
    let client = umls_http::reqwest::Client::default();

    let url = mock_server
        .base_url()
        .parse::<Url>()
        .expect("Valid HTTP url string should be parse to Url.")
        .join("/content/current/AUI/A10134087/children")
        .expect("Valid path should be join to the url.");

    let page = Children::<_, types::Atom, _>::new(url)
        .with_client(client)
        .fetch(&umls_config)
        .await
        .expect("The valid UMLS configuration and value should be able to fetch atom children.");

    assert_eq!(page.size().get(), 25);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().map(|x| x.get()), Some(5));

    let content = page.content();
    let list = content.list();

    assert!(!list.is_empty());
    assert_eq!(list.len(), 25);

    let first = list
        .first()
        .expect("The non-empty list should return first object.");

    assert_eq!(first.ui.as_str(), "A10133642");
    assert!(!first.suppressible);
    assert!(!first.obsolete);
    assert_eq!(first.root_source.as_str(), "HL7V3.0");
    assert_eq!(first.term_type.as_str(), "PT");
    assert_eq!(first.language.as_str(), "ENG");
    assert_eq!(first.name.as_str(), "CecostomyRoute");

    let last = list
        .last()
        .expect("The non-empty list should return last object");

    assert_eq!(last.ui.as_str(), "A10133781");
    assert!(!last.suppressible);
    assert!(!last.obsolete);
    assert_eq!(last.root_source.as_str(), "HL7V3.0");
    assert_eq!(last.term_type.as_str(), "PT");
    assert_eq!(last.language.as_str(), "ENG");
    assert_eq!(last.name.as_str(), "IntracisternalRoute");

    let object = list
        .get(15)
        .expect("The list with length 25 should return object at index 15");

    assert_eq!(object.ui.as_str(), "A10133772");
    assert!(!object.suppressible);
    assert!(!object.obsolete);
    assert_eq!(object.root_source.as_str(), "HL7V3.0");
    assert_eq!(object.term_type.as_str(), "PT");
    assert_eq!(object.language.as_str(), "ENG");
    assert_eq!(object.name.as_str(), "IntrabronchialRoute");

    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_source_asserted_children_using_url() {
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/source/SNOMEDCT_US/9468002/children")
                .query_param("apiKey", "some_api_key")
                .header("ACCEPT", "application/json");

            let str = include_str!("./fixtures/source_asserted_children_page_1.json");
            let json_value = serde_json::from_str::<serde_json::Value>(str)
                .expect("Valid JSON string should be parse to value");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let umls_config = umls_config(&mock_server.base_url());
    let client = umls_http::reqwest::Client::default();

    let url = mock_server
        .base_url()
        .parse::<Url>()
        .expect("Valie HTTP url string should be parsed to URL")
        .join("/content/current/source/SNOMEDCT_US/9468002/children")
        .expect("The url given as string should be join  when the url is a base url");

    let page= Children::<_, types::Source, _>::new(url)
        .with_client(client)
        .fetch(&umls_config)
        .await.expect("The source-asserted children should be fetched for valid umls configuration and parsed url");

    assert_eq!(page.size().get(), 25);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().map(|x| x.get()), Some(1));

    let content = page.content();
    let list = content.list();
    assert!(!list.is_empty());
    assert_eq!(list.len(), 14);

    let first = list
        .first()
        .expect("The non-empty list should return first object.");

    assert_eq!(first.ui().as_str(), "42818005");
    assert_eq!(
        first.name().as_str(),
        "Closed fracture of scaphoid bone of wrist"
    );
    assert_eq!(first.root_source().as_str(), "SNOMEDCT_US");
    assert!(!first.suppressible());
    assert!(!first.obsolete());
    assert_eq!(first.cv_member_count(), 0);
    assert_eq!(first.atom_count(), 6);
    assert_eq!(
        first.relations().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2024AA/source/SNOMEDCT_US/42818005/relations"
        )
    );

    let last = list
        .last()
        .expect("The non-empty list should return first object");

    assert_eq!(last.ui().as_str(), "208375001");
    assert_eq!(
        last.name().as_str(),
        "Closed fracture of multiple carpal bones"
    );
    assert_eq!(last.root_source().as_str(), "SNOMEDCT_US");
    assert!(!last.suppressible());
    assert!(!last.obsolete());
    assert_eq!(last.cv_member_count(), 0);
    assert_eq!(last.atom_count(), 4);
    assert_eq!(
        last.relations().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2024AA/source/SNOMEDCT_US/208375001/relations"
        )
    );

    let object = list
        .get(6)
        .expect("The list of length 14 should return object at index 6");

    assert_eq!(object.ui().as_str(), "37633006");
    assert_eq!(
        object.name().as_str(),
        "Closed fracture of lunate bone of wrist"
    );
    assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(object.cv_member_count(), 0);
    assert_eq!(object.atom_count(), 4);
    assert_eq!(
        object.relations().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2024AA/source/SNOMEDCT_US/37633006/relations"
        )
    );

    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_source_asserted_children_using_source_concept() {
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/source/SNOMEDCT_US/9468002/children")
                .query_param("apiKey", "some_api_key")
                .header("ACCEPT", "application/json");

            let str = include_str!("./fixtures/source_asserted_children_page_1.json");
            let json_value = serde_json::from_str::<serde_json::Value>(str)
                .expect("Valid JSON string should be parse to value");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let umls_config = umls_config(&mock_server.base_url());
    let client = umls_http::reqwest::Client::default();

    let source = "SNOMEDCT_US"
        .parse()
        .expect("Non-empty string should be parse to DisplayName");
    let code = "9468002"
        .parse()
        .expect("Non-empty string should be parsed to DisplayName");
    let source_concept = SourceConcept::new(source, code);

    let page= Children::<_, types::Source, _>::new(source_concept)
        .with_client(client)
        .fetch(&umls_config)
        .await.expect("The source-asserted children should be fetched for valid umls configuration and parsed url");

    assert_eq!(page.size().get(), 25);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().map(|x| x.get()), Some(1));

    let content = page.content();
    let list = content.list();
    assert!(!list.is_empty());
    assert_eq!(list.len(), 14);

    let first = list
        .first()
        .expect("The non-empty list should return first object.");

    assert_eq!(first.ui().as_str(), "42818005");
    assert_eq!(
        first.name().as_str(),
        "Closed fracture of scaphoid bone of wrist"
    );
    assert_eq!(first.root_source().as_str(), "SNOMEDCT_US");
    assert!(!first.suppressible());
    assert!(!first.obsolete());
    assert_eq!(first.cv_member_count(), 0);
    assert_eq!(first.atom_count(), 6);
    assert_eq!(
        first.relations().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2024AA/source/SNOMEDCT_US/42818005/relations"
        )
    );

    let last = list
        .last()
        .expect("The non-empty list should return first object");

    assert_eq!(last.ui().as_str(), "208375001");
    assert_eq!(
        last.name().as_str(),
        "Closed fracture of multiple carpal bones"
    );
    assert_eq!(last.root_source().as_str(), "SNOMEDCT_US");
    assert!(!last.suppressible());
    assert!(!last.obsolete());
    assert_eq!(last.cv_member_count(), 0);
    assert_eq!(last.atom_count(), 4);
    assert_eq!(
        last.relations().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2024AA/source/SNOMEDCT_US/208375001/relations"
        )
    );

    let object = list
        .get(6)
        .expect("The list of length 14 should return object at index 6");

    assert_eq!(object.ui().as_str(), "37633006");
    assert_eq!(
        object.name().as_str(),
        "Closed fracture of lunate bone of wrist"
    );
    assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(object.cv_member_count(), 0);
    assert_eq!(object.atom_count(), 4);
    assert_eq!(
        object.relations().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2024AA/source/SNOMEDCT_US/37633006/relations"
        )
    );

    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_source_asserted_children_using_source_concept_in_batch() {
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/source/SNOMEDCT_US/9468002/children")
                .query_param("apiKey", "some_api_key")
                .query_param("pageNumber", "1")
                .query_param("pageSize", "25")
                .header("ACCEPT", "application/json");

            let str = include_str!("./fixtures/source_asserted_children_page_1.json");
            let json_value = serde_json::from_str::<serde_json::Value>(str)
                .expect("Valid JSON string should be parse to value");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let umls_config = umls_config(&mock_server.base_url());
    let client = umls_http::reqwest::Client::default();

    let source = "SNOMEDCT_US"
        .parse()
        .expect("Non-empty string should be parse to DisplayName");
    let code = "9468002"
        .parse()
        .expect("Non-empty string should be parsed to DisplayName");
    let source_concept = SourceConcept::new(source, code);

    let size = 25
        .try_into()
        .expect("The non-zero u64 value should be converted to NonZerou64");
    let number = 1
        .try_into()
        .expect("The non-zero u64 value should be converted to NonZerou64");
    let batch = Batch::new(size, number, source_concept);

    let page= Children::<_, types::Source, _>::new(batch)
        .with_client(client)
        .fetch(&umls_config)
        .await.expect("The source-asserted children should be fetched for valid umls configuration and parsed url").into_page();

    assert_eq!(page.size().get(), 25);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().get(), 1);

    let content = page.content();
    let list = content.list();
    assert!(!list.is_empty());
    assert_eq!(list.len(), 14);

    let first = list
        .first()
        .expect("The non-empty list should return first object.");

    assert_eq!(first.ui().as_str(), "42818005");
    assert_eq!(
        first.name().as_str(),
        "Closed fracture of scaphoid bone of wrist"
    );
    assert_eq!(first.root_source().as_str(), "SNOMEDCT_US");
    assert!(!first.suppressible());
    assert!(!first.obsolete());
    assert_eq!(first.cv_member_count(), 0);
    assert_eq!(first.atom_count(), 6);
    assert_eq!(
        first.relations().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2024AA/source/SNOMEDCT_US/42818005/relations"
        )
    );

    let last = list
        .last()
        .expect("The non-empty list should return first object");

    assert_eq!(last.ui().as_str(), "208375001");
    assert_eq!(
        last.name().as_str(),
        "Closed fracture of multiple carpal bones"
    );
    assert_eq!(last.root_source().as_str(), "SNOMEDCT_US");
    assert!(!last.suppressible());
    assert!(!last.obsolete());
    assert_eq!(last.cv_member_count(), 0);
    assert_eq!(last.atom_count(), 4);
    assert_eq!(
        last.relations().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2024AA/source/SNOMEDCT_US/208375001/relations"
        )
    );

    let object = list
        .get(6)
        .expect("The list of length 14 should return object at index 6");

    assert_eq!(object.ui().as_str(), "37633006");
    assert_eq!(
        object.name().as_str(),
        "Closed fracture of lunate bone of wrist"
    );
    assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(object.cv_member_count(), 0);
    assert_eq!(object.atom_count(), 4);
    assert_eq!(
        object.relations().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2024AA/source/SNOMEDCT_US/37633006/relations"
        )
    );

    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_atom_children_using_aui() {
    let _ = env_logger::builder().is_test(true).try_init();
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/AUI/A10134087/children")
                .header("ACCEPT", "application/json")
                .query_param("apiKey", "some_api_key");

            let str = include_str!("./fixtures/atom_children_page_1.json");
            let json_value = serde_json::from_str::<serde_json::Value>(str)
                .expect("The valid JSON string should be deserialized to value.");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let umls_config = umls_config(&mock_server.base_url());
    let client = umls_http::reqwest::Client::default();

    let aui = "A10134087"
        .parse::<Aui>()
        .expect("Valid AUI format string should parse to Aui");

    let page = Children::<_, types::Atom, _>::new(aui)
        .with_client(client)
        .fetch(&umls_config)
        .await
        .expect("The valid UMLS configuration and value should be able to fetch atom children.");

    assert_eq!(page.size().get(), 25);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().map(|x| x.get()), Some(5));

    let content = page.content();
    let list = content.list();

    assert!(!list.is_empty());
    assert_eq!(list.len(), 25);

    let first = list
        .first()
        .expect("The non-empty list should return first object.");

    assert_eq!(first.ui.as_str(), "A10133642");
    assert!(!first.suppressible);
    assert!(!first.obsolete);
    assert_eq!(first.root_source.as_str(), "HL7V3.0");
    assert_eq!(first.term_type.as_str(), "PT");
    assert_eq!(first.language.as_str(), "ENG");
    assert_eq!(first.name.as_str(), "CecostomyRoute");

    let last = list
        .last()
        .expect("The non-empty list should return last object");

    assert_eq!(last.ui.as_str(), "A10133781");
    assert!(!last.suppressible);
    assert!(!last.obsolete);
    assert_eq!(last.root_source.as_str(), "HL7V3.0");
    assert_eq!(last.term_type.as_str(), "PT");
    assert_eq!(last.language.as_str(), "ENG");
    assert_eq!(last.name.as_str(), "IntracisternalRoute");

    let object = list
        .get(15)
        .expect("The list with length 25 should return object at index 15");

    assert_eq!(object.ui.as_str(), "A10133772");
    assert!(!object.suppressible);
    assert!(!object.obsolete);
    assert_eq!(object.root_source.as_str(), "HL7V3.0");
    assert_eq!(object.term_type.as_str(), "PT");
    assert_eq!(object.language.as_str(), "ENG");
    assert_eq!(object.name.as_str(), "IntrabronchialRoute");

    mock.assert_async().await;
}
