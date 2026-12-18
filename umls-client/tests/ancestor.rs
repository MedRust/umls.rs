//! Test UMLS ancestor client.
#![cfg(feature = "reqwest")]

use httpmock::MockServer;
use umls_client::{
    ancestor::Ancestor,
    config,
    core::aui::Aui,
    dto::{batch::Batch, source::SourceConcept},
    types,
};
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
async fn fetch_atom_ancestors_using_url() {
    _ = env_logger::builder().is_test(true).try_init();
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/AUI/A10134087/ancestors")
                .query_param("apiKey", "some_api_key");

            let s = include_str!("./fixtures/atom_ancestors_page_1.json");
            let json_value = serde_json::from_str::<serde_json::Value>(s)
                .expect("The valid JSON should be deserialize to JSON value object.");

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
        .unwrap()
        .join("/content/current/AUI/A10134087/ancestors")
        .unwrap();

    let page = Ancestor::<_, types::Atom, _>::new(url)
        .with_client(client)
        .fetch(&umls_config)
        .await
        .expect("The valid configuration should sent request to http server");

    assert_eq!(page.size().get(), 25);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().map(|x| x.get()), Some(1));

    let content = page.content();
    let list = content.list();
    assert!(!list.is_empty());
    assert_eq!(list.len(), 2);

    let first = list
        .first()
        .expect("The non empty ancestors list should return first atom response object");
    assert_eq!(first.ui.as_str(), "A19720766");
    assert_eq!(first.root_source.as_str(), "HL7V3.0");
    assert!(!first.suppressible);
    assert!(!first.obsolete);
    assert_eq!(first.term_type.as_str(), "CSY");
    assert_eq!(first.language.as_str(), "ENG");
    assert_eq!(first.name.as_str(), "RouteOfAdministration");

    let last = list
        .last()
        .expect("The list with length 2 should return the last or second atom response object.");
    assert_eq!(last.ui.as_str(), "A8319021");
    assert_eq!(last.root_source.as_str(), "SRC");
    assert!(!last.suppressible);
    assert!(!last.obsolete);
    assert_eq!(last.term_type.as_str(), "RHT");
    assert_eq!(last.language.as_str(), "ENG");
    assert_eq!(last.name.as_str(), "HL7 Version 3.0");

    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_atom_ancestors_returns_single_atoms_page_for_aui() {
    _ = env_logger::builder().is_test(true).try_init();
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/AUI/A10134087/ancestors")
                .query_param("apiKey", "some_api_key")
                .query_param("pageSize", "25")
                .query_param("pageNumber", "1")
                .header("ACCEPT", "application/json");

            let s = include_str!("./fixtures/atom_ancestors_page_1.json");
            let json_value = serde_json::from_str::<serde_json::Value>(s)
                .expect("The valid JSON should be deserialize to JSON value object.");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let umls_config = umls_config(&mock_server.base_url());
    let client = umls_http::reqwest::Client::default();

    let aui = "A10134087"
        .parse::<Aui>()
        .expect("The valid formatted AUI string should be parsed to `Aui` object.");

    let page = Ancestor::<_, types::Atom, _>::new(aui)
        .with_client(client)
        .fetch(&umls_config)
        .await
        .expect("The valid configuration should sent request to http server.");

    assert_eq!(page.size().get(), 25);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().map(|x| x.get()), Some(1));

    let content = page.content();
    let list = content.list();
    assert!(!list.is_empty());
    assert_eq!(list.len(), 2);

    let first = list
        .first()
        .expect("The non empty ancestors list should return first atom response object");
    assert_eq!(first.ui.as_str(), "A19720766");
    assert_eq!(first.root_source.as_str(), "HL7V3.0");
    assert!(!first.suppressible);
    assert!(!first.obsolete);
    assert_eq!(first.term_type.as_str(), "CSY");
    assert_eq!(first.language.as_str(), "ENG");
    assert_eq!(first.name.as_str(), "RouteOfAdministration");

    let last = list
        .last()
        .expect("The list with length 2 should return the last or second atom response object.");
    assert_eq!(last.ui.as_str(), "A8319021");
    assert_eq!(last.root_source.as_str(), "SRC");
    assert!(!last.suppressible);
    assert!(!last.obsolete);
    assert_eq!(last.term_type.as_str(), "RHT");
    assert_eq!(last.language.as_str(), "ENG");
    assert_eq!(last.name.as_str(), "HL7 Version 3.0");

    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_atom_ancestors_returns_multiple_atom_pages_for_batch_aui() {
    _ = env_logger::builder().is_test(true).try_init();
    let mock_server = MockServer::start_async().await;
    let mock_1 = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/AUI/A10134087/ancestors")
                .query_param("apiKey", "some_api_key")
                .query_param("pageSize", "1")
                .query_param("pageNumber", "1")
                .header("ACCEPT", "application/json");

            let s = include_str!("./fixtures/atom_ancestors_size_1_page_1.json");
            let json_value = serde_json::from_str::<serde_json::Value>(s)
                .expect("The valid JSON should be deserialize to JSON value object.");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let mock_2 = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/AUI/A10134087/ancestors")
                .query_param("apiKey", "some_api_key")
                .query_param("pageSize", "1")
                .query_param("pageNumber", "2")
                .header("ACCEPT", "application/json");

            let s = include_str!("./fixtures/atom_ancestors_size_1_page_2.json");
            let json_value = serde_json::from_str::<serde_json::Value>(s)
                .expect("The valid JSON should be deserialize to JSON value object.");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let umls_config = umls_config(&mock_server.base_url());
    let client = umls_http::reqwest::Client::default();

    let aui = "A10134087"
        .parse::<Aui>()
        .expect("The valid formatted AUI string should be parsed to `Aui` object.");
    let size = 1
        .try_into()
        .expect("The non-zero value should be converted to NonZeroU64");
    let number = 1
        .try_into()
        .expect("The non-zero page number should be converted to NonZeroU64");
    let batch = Batch::new(size, number, aui);

    let response = Ancestor::<_, types::Atom, _>::new(batch)
        .with_client(client)
        .fetch(&umls_config)
        .await
        .expect("The valid configuration should sent request to http server.");

    let page = response.into_page();
    assert_eq!(page.size().get(), 1);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().get(), 2);
    assert!(page.has_next());
    assert!(!page.has_previous());

    let content = page.content();
    let list = content.list();
    assert!(!list.is_empty());
    assert_eq!(list.len(), 1);

    let first = list
        .first()
        .expect("The non empty ancestors list should return first atom response object");
    assert_eq!(first.ui.as_str(), "A19720766");
    assert_eq!(first.root_source.as_str(), "HL7V3.0");
    assert!(!first.suppressible);
    assert!(!first.obsolete);
    assert_eq!(first.term_type.as_str(), "CSY");
    assert_eq!(first.language.as_str(), "ENG");
    assert_eq!(first.name.as_str(), "RouteOfAdministration");

    let response = page.next().expect("").fetch(&umls_config).await.expect("");

    let page = response.into_page();
    assert_eq!(page.size().get(), 1);
    assert_eq!(page.number().get(), 2);
    assert_eq!(page.count().get(), 2);
    assert!(!page.has_next());
    assert!(page.has_previous());

    let content = page.content();
    let list = content.list();
    assert!(!list.is_empty());
    assert_eq!(list.len(), 1);

    let first = list
        .first()
        .expect("The list with length 2 should return the first or second atom response object.");
    assert_eq!(first.ui.as_str(), "A8319021");
    assert_eq!(first.root_source.as_str(), "SRC");
    assert!(!first.suppressible);
    assert!(!first.obsolete);
    assert_eq!(first.term_type.as_str(), "RHT");
    assert_eq!(first.language.as_str(), "ENG");
    assert_eq!(first.name.as_str(), "HL7 Version 3.0");

    mock_1.assert_async().await;
    mock_2.assert_async().await;
}

#[tokio::test]
async fn fetch_source_ancestors_returns_single_ancestors_page_using_url() {
    _ = env_logger::builder().is_test(true).try_init();
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/source/SNOMEDCT_US/9468002/ancestors")
                .query_param("apiKey", "some_api_key")
                .header("ACCEPT", "application/json");

            let s = include_str!("./fixtures/source_ancestors_page_1.json");
            let json_value = serde_json::from_str::<serde_json::Value>(s)
                .expect("The value JSON should be deserialize into serde json value object.");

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
        .unwrap()
        .join("/content/current/source/SNOMEDCT_US/9468002/ancestors")
        .unwrap();

    let page = Ancestor::<_, types::Source, _>::new(url)
        .with_client(client)
        .fetch(&umls_config)
        .await
        .expect("The valid configuration should return successful single page response");
    assert_eq!(page.size().get(), 25);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().map(|x| x.get()), Some(2));

    let content = page.content();
    let list = content.list();
    assert!(!list.is_empty());
    assert_eq!(list.len(), 25);

    let first = list
        .first()
        .expect("The non-empty content list should return first payload object");
    let object = first
        .clone()
        .source_atom_cluster()
        .expect("The first object class type should be `SourceAtomCluster`");
    assert_eq!(object.ui().as_str(), "423125000");
    assert_eq!(object.name().as_str(), "Closed fracture");
    assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
    assert_eq!(object.atom_count(), 3);
    assert_eq!(object.cv_member_count(), 0);
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(
        object.relations().as_ref().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/relations"
        )
    );
    assert_eq!(
        object.children().as_ref().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/children"
        )
    );

    let last = list
        .last()
        .expect("The non-empty content list should return last payload object");
    let object = last
        .clone()
        .source_atom_cluster()
        .expect("The last object class type should be `SourceAtomCluster`");
    assert_eq!(object.ui().as_str(), "1303397005");
    assert_eq!(object.name().as_str(), "Fracture of bone of wrist region");
    assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
    assert_eq!(object.atom_count(), 2);
    assert_eq!(object.cv_member_count(), 0);
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(
        object.relations().as_ref().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/relations"
        )
    );
    assert_eq!(
        object.children().as_ref().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/children"
        )
    );

    let object = list
        .get(3)
        .expect("The list with length 25 should return payload at index 3");
    let object = object
        .clone()
        .source_atom_cluster()
        .expect("The object at index class type should be `SourceAtomCluster`");
    assert_eq!(object.ui().as_str(), "82065001");
    assert_eq!(object.name().as_str(), "Fracture of carpal bone");
    assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
    assert_eq!(object.atom_count(), 7);
    assert_eq!(object.cv_member_count(), 0);
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(
        object.relations().as_ref().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/82065001/relations"
        )
    );
    assert_eq!(
        object.children().as_ref().map(|x| x.value().as_str()),
        Some("https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/82065001/children")
    );

    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_source_ancestors_returns_single_ancestors_page_for_source_concept() {
    _ = env_logger::builder().is_test(true).try_init();
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/source/SNOMEDCT_US/9468002/ancestors")
                .query_param("apiKey", "some_api_key")
                .query_param("pageSize", "25")
                .query_param("pageNumber", "1")
                .header("ACCEPT", "application/json");

            let s = include_str!("./fixtures/source_ancestors_page_1.json");
            let json_value = serde_json::from_str::<serde_json::Value>(s)
                .expect("The value JSON should be deserialize into serde json value object.");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let umls_config = umls_config(&mock_server.base_url());
    let client = umls_http::reqwest::Client::default();
    let source = "SNOMEDCT_US"
        .parse()
        .expect("The non-empty string should be parsed to display name.");
    let code = "9468002"
        .parse()
        .expect("The non-empty string should be parsed to display name");
    let source_concept = SourceConcept::new(source, code);

    let page = Ancestor::<_, types::Source, _>::new(source_concept)
        .with_client(client)
        .fetch(&umls_config)
        .await
        .expect("The valid configuration should return successful single page response");
    assert_eq!(page.size().get(), 25);
    assert_eq!(page.number().get(), 1);
    // assert_eq!(page.count().map(|x| x.get()), 2);

    let content = page.content();
    let list = content.list();
    assert!(!list.is_empty());
    assert_eq!(list.len(), 25);

    let first = list
        .first()
        .expect("The non-empty content list should return first payload object");
    let object = first
        .clone()
        .source_atom_cluster()
        .expect("The first object class type should be `SourceAtomCluster`");
    assert_eq!(object.ui().as_str(), "423125000");
    assert_eq!(object.name().as_str(), "Closed fracture");
    assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
    assert_eq!(object.atom_count(), 3);
    assert_eq!(object.cv_member_count(), 0);
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(
        object.relations().as_ref().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/relations"
        )
    );
    assert_eq!(
        object.children().as_ref().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/children"
        )
    );

    let last = list
        .last()
        .expect("The non-empty content list should return last payload object");
    let object = last
        .clone()
        .source_atom_cluster()
        .expect("The last object class type should be `SourceAtomCluster`");
    assert_eq!(object.ui().as_str(), "1303397005");
    assert_eq!(object.name().as_str(), "Fracture of bone of wrist region");
    assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
    assert_eq!(object.atom_count(), 2);
    assert_eq!(object.cv_member_count(), 0);
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(
        object.relations().as_ref().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/relations"
        )
    );
    assert_eq!(
        object.children().as_ref().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/1303397005/children"
        )
    );

    let object = list
        .get(3)
        .expect("The list with length 25 should return payload at index 3");
    let object = object
        .clone()
        .source_atom_cluster()
        .expect("The object at index class type should be `SourceAtomCluster`");
    assert_eq!(object.ui().as_str(), "82065001");
    assert_eq!(object.name().as_str(), "Fracture of carpal bone");
    assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
    assert_eq!(object.atom_count(), 7);
    assert_eq!(object.cv_member_count(), 0);
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(
        object.relations().as_ref().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/82065001/relations"
        )
    );
    assert_eq!(
        object.children().as_ref().map(|x| x.value().as_str()),
        Some("https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/82065001/children")
    );

    mock.assert_async().await;
}

#[tokio::test]
async fn fetch_source_ancestors_returns_multiple_ancestors_page_for_batch_source_concept() {
    _ = env_logger::builder().is_test(true).try_init();
    let mock_server = MockServer::start_async().await;
    let mock_1 = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/source/SNOMEDCT_US/9468002/ancestors")
                .query_param("apiKey", "some_api_key")
                .query_param("pageSize", "1")
                .query_param("pageNumber", "1")
                .header("ACCEPT", "application/json");

            let s = include_str!("./fixtures/source_ancestors_size_1_page_1.json");
            let json_value = serde_json::from_str::<serde_json::Value>(s)
                .expect("The value JSON should be deserialize into serde json value object.");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let mock_2 = mock_server
        .mock_async(|when, then| {
            when.method("GET")
                .path("/content/current/source/SNOMEDCT_US/9468002/ancestors")
                .query_param("apiKey", "some_api_key")
                .query_param("pageSize", "1")
                .query_param("pageNumber", "2")
                .header("ACCEPT", "application/json");

            let s = include_str!("./fixtures/source_ancestors_size_1_page_2.json");
            let json_value = serde_json::from_str::<serde_json::Value>(s)
                .expect("The value JSON should be deserialize into serde json value object.");

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(json_value);
        })
        .await;

    let umls_config = umls_config(&mock_server.base_url());
    let client = umls_http::reqwest::Client::default();
    let source = "SNOMEDCT_US"
        .parse()
        .expect("The non-empty string should be parsed to display name.");
    let code = "9468002"
        .parse()
        .expect("The non-empty string should be parsed to display name");
    let source_concept = SourceConcept::new(source, code);

    let size = 1
        .try_into()
        .expect("The non-zero page size should be converted to NonZeroU64");
    let number = 1
        .try_into()
        .expect("The non-zero page number should be converted to NonZeroU64");
    let batch = Batch::new(size, number, source_concept);

    let response = Ancestor::<_, types::Source, _>::new(batch)
        .with_client(client)
        .fetch(&umls_config)
        .await
        .expect("The valid configuration should return successful single page response");

    let page = response.into_page();

    assert_eq!(page.size().get(), 1);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().get(), 36);
    assert!(page.has_next());
    assert!(!page.has_previous());

    let content = page.content();
    let list = content.list();
    assert!(!list.is_empty());
    assert_eq!(list.len(), 1);

    let first = list
        .first()
        .expect("The non-empty content list should return first payload object");
    let object = first
        .clone()
        .source_atom_cluster()
        .expect("The first object class type should be `SourceAtomCluster`");
    assert_eq!(object.ui().as_str(), "423125000");
    assert_eq!(object.name().as_str(), "Closed fracture");
    assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
    assert_eq!(object.atom_count(), 3);
    assert_eq!(object.cv_member_count(), 0);
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(
        object.relations().as_ref().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/relations"
        )
    );
    assert_eq!(
        object.children().as_ref().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/423125000/children"
        )
    );

    let response = page.next().expect("").fetch(&umls_config).await.expect("");

    let page = response.into_page();
    assert_eq!(page.size().get(), 1);
    assert_eq!(page.number().get(), 2);
    assert_eq!(page.count().get(), 36);
    assert!(page.has_next());
    assert!(page.has_previous());

    let content = page.content();
    let list = content.list();

    let first = list
        .first()
        .expect("The non-empty content list should return first payload object");
    let object = first
        .clone()
        .source_atom_cluster()
        .expect("The last object class type should be `SourceAtomCluster`");
    assert_eq!(object.ui().as_str(), "64572001");
    assert_eq!(object.name().as_str(), "Disease");
    assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
    assert_eq!(object.atom_count(), 15);
    assert_eq!(object.cv_member_count(), 0);
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(
        object.relations().as_ref().map(|x| x.value().as_str()),
        Some(
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/relations"
        )
    );
    assert_eq!(
        object.children().as_ref().map(|x| x.value().as_str()),
        Some("https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/64572001/children")
    );

    mock_1.assert_async().await;
    mock_2.assert_async().await;
}
