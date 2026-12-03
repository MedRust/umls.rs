//! Test relations integration tests.
//!
#![cfg(feature = "reqwest")]

use httpmock::{Method::GET, MockServer};
use serde_json::Value;
use umls_client::{
    config,
    core::cui::Cui,
    dto::{batch::Batch, source::SourceConcept},
    relation::{self, Relation, config::Config},
    types,
};
use url::Url;

#[tokio::test]
async fn fetch_concept_relation_first_page() -> Result<(), Box<dyn std::error::Error>> {
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/content/current/CUI/C0010200/relations")
                .query_param_exists("apiKey");
            let json_data = include_str!("fixtures/concept_relations.json");
            let json_value: Value = serde_json::from_str(json_data).unwrap();
            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body_obj(&json_value);
        })
        .await;

    let base_url = mock_server.base_url().parse()?;
    let umls_config = config::Config::builder("some_api_key")
        .base_url(base_url)
        .build()?;

    let client = umls_http::reqwest::Client::default();

    let cui = "C0010200".parse::<Cui>()?;
    let config = Config::builder().target(cui).build()?;

    let response = Relation::new(config)
        .with_client(client)
        .fetch(&umls_config)
        .await?;

    assert_eq!(response.list().len(), 25);

    mock.assert_async().await;

    Ok(())
}

#[tokio::test]
async fn fetch_concept_relation_batch_pages() -> Result<(), Box<dyn std::error::Error>> {
    let mock_server = MockServer::start_async().await;
    let mock_page_1 = mock_server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/content/current/CUI/C0010200/relations")
                .query_param_exists("apiKey")
                .query_param("pageNumber", "1")
                .query_param("pageSize", "25");
            let json_data = include_str!("fixtures/concept_relations.json");
            let json_value: Value = serde_json::from_str(json_data).unwrap();
            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body_obj(&json_value);
        })
        .await;

    let mock_page_2 = mock_server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/content/current/CUI/C0010200/relations")
                .query_param_exists("apiKey")
                .query_param("pageNumber", "2")
                .query_param("pageSize", "25");
            let json_data = include_str!("fixtures/concept_relations.json");
            let json_value: Value = serde_json::from_str(json_data).unwrap();
            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body_obj(&json_value);
        })
        .await;

    let base_url = mock_server.base_url().parse()?;
    let umls_config = config::Config::builder("some_api_key")
        .base_url(base_url)
        .build()?;

    let client = umls_http::reqwest::Client::default();

    let cui = "C0010200".parse()?;
    let config = Config::builder().target(cui).build()?;
    let batch = Batch::new(25.try_into()?, 1.try_into()?, config);

    Relation::<_, types::Concept, _>::new(batch)
        .with_client(client)
        .fetch(&umls_config)
        .await?
        .into_page()
        .next()?
        .fetch(&umls_config)
        .await?;

    mock_page_1.assert_async().await;
    mock_page_2.assert_async().await;

    Ok(())
}

#[tokio::test]
async fn fetch_concept_relation_using_url() -> Result<(), Box<dyn std::error::Error>> {
    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/content/current/CUI/C0010200/relations")
                .query_param_exists("apiKey");
            let json_data = include_str!("fixtures/concept_relations.json");
            let json_value: Value = serde_json::from_str(json_data).unwrap();
            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body_obj(&json_value);
        })
        .await;

    let base_url = mock_server.base_url().parse()?;
    let umls_config = config::Config::builder("some_api_key")
        .base_url(base_url)
        .build()?;

    let cui = "C0010200".parse::<Cui>()?;

    let client = umls_http::reqwest::Client::default();
    let config = relation::config::Config::builder().target(cui).build()?;

    Relation::new(config)
        .with_client(client)
        .fetch(&umls_config)
        .await?;

    mock.assert_async().await;

    Ok(())
}

#[tokio::test]
async fn fetch_source_asserted_relation_using_url() -> Result<(), Box<dyn std::error::Error>> {
    _ = env_logger::builder().is_test(true).try_init();

    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.path("/content/current/source/LNC/44255-8/relations")
                .query_param("apiKey", "some_api_key")
                .query_param("pageNumber", "1")
                .query_param("pageSize", "1")
                .method("GET")
                .header("ACCEPT", "application/json");

            let json_data = include_str!("fixtures/source_asserted_relation_page_1.json");
            let body: Value = serde_json::from_str(json_data).unwrap();

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(body);
        })
        .await;

    let base_url: Url = mock_server.base_url().parse()?;

    let url =
        base_url.join("/content/current/source/LNC/44255-8/relations?pageSize=1&pageNumber=1")?;

    let umls_config = config::Config::builder("some_api_key")
        .base_url(base_url)
        .build()?;

    let client = umls_http::reqwest::Client::default();

    Relation::<_, types::Source, _>::new(url)
        .with_client(client)
        .fetch(&umls_config)
        .await?;

    mock.assert_async().await;
    Ok(())
}

#[tokio::test]
async fn fetch_source_asserted_relation_using_default_configuration()
-> Result<(), Box<dyn std::error::Error>> {
    _ = env_logger::builder().is_test(true).try_init();

    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.path("/content/current/source/LNC/44255-8/relations")
                .query_param("apiKey", "some_api_key")
                .query_param("pageNumber", "1")
                .query_param("pageSize", "25")
                .method("GET")
                .header("ACCEPT", "application/json");

            let json_data = include_str!("fixtures/source_asserted_relation_page_1.json");
            let body: Value = serde_json::from_str(json_data).unwrap();

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(body);
        })
        .await;

    let base_url: Url = mock_server.base_url().parse()?;

    let umls_config = config::Config::builder("some_api_key")
        .base_url(base_url)
        .build()?;

    let source = "LNC".parse()?;
    let code = "44255-8".parse()?;
    let source_concept = SourceConcept::new(source, code);

    let config = relation::config::Config::builder()
        .target(source_concept)
        .build()?;

    let client = umls_http::reqwest::Client::default();

    let page = Relation::<_, types::Source, _>::new(config)
        .with_client(client)
        .fetch(&umls_config)
        .await?;

    assert_eq!(page.size().get(), 1);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().map(|x| x.get()), Some(35));

    let content = page.into_content();
    assert_eq!(content.list().len(), 1);

    let list = content.into_list();
    assert!(!list.is_empty());

    let object = list
        .first()
        .expect("The non-list should containt at-least one object")
        .clone(); // Need for conver to AtomClusterRelation in next command.

    assert!(object.is_atom_cluster_relation_class_type());

    let object = object.try_into_atom_cluster_relation()
        .expect("Should be able to convert to `AtomClusterRelation` when the object class type is `AtomClusterRelation`");

    assert_eq!(object.ui().as_str(), "R147232259");
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(object.source_ui(), None);
    assert_eq!(object.root_source().as_str(), "LNC");
    assert_eq!(object.group_id(), None);
    assert_eq!(object.attribute_count(), 0);
    assert_eq!(object.relation_label().as_str(), "CHD");
    assert_eq!(object.additional_relation_label(), None);
    assert_eq!(
        object.related_id_name().as_str(),
        "Patient Health Questionnaire (PHQ)"
    );

    mock.assert_async().await;
    Ok(())
}

#[tokio::test]
async fn fetch_source_asserted_relation_using_default_configuration_in_batch()
-> Result<(), Box<dyn std::error::Error>> {
    _ = env_logger::builder().is_test(true).try_init();

    let mock_server = MockServer::start_async().await;
    let mock_page_1 = mock_server
        .mock_async(|when, then| {
            when.path("/content/current/source/LNC/44255-8/relations")
                .query_param("apiKey", "some_api_key")
                .query_param("includeRelationLabels", "")
                .query_param("includeAdditionalRelationLabels", "")
                .query_param("includeObsolete", "false")
                .query_param("includeSuppressible", "false")
                .query_param("pageNumber", "1")
                .query_param("pageSize", "25")
                .method("GET")
                .header("ACCEPT", "application/json");

            let json_data = include_str!("fixtures/source_asserted_relation_page_1.json");
            let body: Value = serde_json::from_str(json_data).unwrap();

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(body);
        })
        .await;

    let mock_page_2 = mock_server
        .mock_async(|when, then| {
            when.path("/content/current/source/LNC/44255-8/relations")
                .query_param("apiKey", "some_api_key")
                .query_param("includeRelationLabels", "")
                .query_param("includeAdditionalRelationLabels", "")
                .query_param("includeObsolete", "false")
                .query_param("includeSuppressible", "false")
                .query_param("pageNumber", "2")
                .query_param("pageSize", "25")
                .method("GET")
                .header("ACCEPT", "application/json");

            let json_data = include_str!("fixtures/source_asserted_relation_page_2.json");
            let body: Value = serde_json::from_str(json_data).unwrap();

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(body);
        })
        .await;

    let base_url: Url = mock_server.base_url().parse()?;

    let umls_config = config::Config::builder("some_api_key")
        .base_url(base_url)
        .build()?;

    let source = "LNC".parse()?;
    let code = "44255-8".parse()?;
    let source_concept = SourceConcept::new(source, code);

    let config = relation::config::Config::builder()
        .target(source_concept)
        .build()?;

    let batch = Batch::new(25.try_into()?, 1.try_into()?, config);

    let client = umls_http::reqwest::Client::default();

    let response = Relation::<_, types::Source, _>::new(batch)
        .with_client(client)
        .fetch(&umls_config)
        .await?;

    let page = response.into_page();

    assert_eq!(page.size().get(), 1);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().get(), 35);

    let content = page.content();
    assert_eq!(content.list().len(), 1);

    let list = content.list();
    assert!(!list.is_empty());

    let object = list
        .first()
        .expect("The non-list should containt at-least one object")
        .clone(); // Need for conver to AtomClusterRelation in next command.

    assert!(object.is_atom_cluster_relation_class_type());

    let object = object.try_into_atom_cluster_relation()
        .expect("Should be able to convert to `AtomClusterRelation` when the object class type is `AtomClusterRelation`");

    assert_eq!(object.ui().as_str(), "R147232259");
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(object.source_ui(), None);
    assert_eq!(object.root_source().as_str(), "LNC");
    assert_eq!(object.group_id(), None);
    assert_eq!(object.attribute_count(), 0);
    assert_eq!(object.relation_label().as_str(), "CHD");
    assert_eq!(object.additional_relation_label(), None);
    assert_eq!(
        object.related_id_name().as_str(),
        "Patient Health Questionnaire (PHQ)"
    );

    let response = page
        .next()
        .expect("Should return configured relation object for page number greater then page count")
        .fetch(&umls_config)
        .await
        .expect("Should return response of next page number");

    let page = response.into_page();

    assert!(page.has_next());
    assert!(page.has_previous());
    assert_eq!(page.size().get(), 1);
    assert_eq!(page.number().get(), 2);
    assert_eq!(page.count().get(), 35);

    let content = page.content();
    assert_eq!(content.list().len(), 1);

    let list = content.list();
    assert!(!list.is_empty());

    let object = list
        .first()
        .expect("The non-list should containt at-least one object")
        .clone(); // Need for conver to AtomClusterRelation in next command.

    assert!(object.is_atom_cluster_relation_class_type());

    let object = object.try_into_atom_cluster_relation()
        .expect("Should be able to convert to `AtomClusterRelation` when the object class type is `AtomClusterRelation`");

    assert_eq!(object.ui().as_str(), "R165380230");
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(object.source_ui(), None);
    assert_eq!(object.root_source().as_str(), "LNC");
    assert_eq!(object.group_id(), None);
    assert_eq!(object.attribute_count(), 0);
    assert_eq!(object.relation_label().as_str(), "RO");
    assert_eq!(
        object.additional_relation_label().map(|x| x.as_str()),
        Some("has_class")
    );
    assert_eq!(
        object.related_id_name().as_str(),
        "PHQ Patient Health Questionnaire"
    );

    let response = page
        .previous()
        .expect("Should return configured relation object to fetch previous page")
        .fetch(&umls_config)
        .await
        .expect("Should return response of start page");

    let page = response.into_page();

    assert!(page.has_next());
    assert!(!page.has_previous());
    assert_eq!(page.size().get(), 1);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().get(), 35);

    let content = page.content();
    assert_eq!(content.list().len(), 1);

    let list = content.list();
    assert!(!list.is_empty());

    let object = list
        .first()
        .expect("The non-list should containt at-least one object")
        .clone(); // Need for conver to AtomClusterRelation in next command.

    assert!(object.is_atom_cluster_relation_class_type());

    let object = object.try_into_atom_cluster_relation()
        .expect("Should be able to convert to `AtomClusterRelation` when the object class type is `AtomClusterRelation`");

    assert_eq!(object.ui().as_str(), "R147232259");
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(object.source_ui(), None);
    assert_eq!(object.root_source().as_str(), "LNC");
    assert_eq!(object.group_id(), None);
    assert_eq!(object.attribute_count(), 0);
    assert_eq!(object.relation_label().as_str(), "CHD");
    assert_eq!(object.additional_relation_label(), None);
    assert_eq!(
        object.related_id_name().as_str(),
        "Patient Health Questionnaire (PHQ)"
    );

    mock_page_1.assert_calls_async(2).await;
    mock_page_2.assert_async().await;
    Ok(())
}

#[tokio::test]
async fn fetch_source_asserted_relation_using_source_concept()
-> Result<(), Box<dyn std::error::Error>> {
    let _ = env_logger::builder().is_test(true).try_init();

    let mock_server = MockServer::start_async().await;
    let mock = mock_server
        .mock_async(|when, then| {
            when.path("/content/current/source/LNC/44255-8/relations")
                .query_param("apiKey", "some_api_key")
                .query_param("pageNumber", "1")
                .query_param("pageSize", "25")
                .method("GET")
                .header("ACCEPT", "application/json");

            let json_data = include_str!("fixtures/source_asserted_relation_page_1.json");
            let body: Value = serde_json::from_str(json_data).unwrap();

            then.status(200)
                .header("CONTENT-TYPE", "application/json")
                .json_body(body);
        })
        .await;

    let base_url: Url = mock_server.base_url().parse()?;

    let umls_config = config::Config::builder("some_api_key")
        .base_url(base_url)
        .build()?;

    let source = "LNC".parse()?;
    let code = "44255-8".parse()?;
    let source_concept = SourceConcept::new(source, code);

    let client = umls_http::reqwest::Client::default();

    let page = Relation::new(source_concept)
        .with_client(client)
        .fetch(&umls_config)
        .await
        .expect("Should fetch source-asserted relations for valid UMLS configuration and source concept");

    assert_eq!(page.size().get(), 1);
    assert_eq!(page.number().get(), 1);
    assert_eq!(page.count().map(|x| x.get()), Some(35));

    let content = page.into_content();
    assert_eq!(content.list().len(), 1);

    let list = content.into_list();
    assert!(!list.is_empty());

    let object = list
        .first()
        .expect("The non-list should containt at-least one object")
        .clone(); // Need for conver to AtomClusterRelation in next command.

    assert!(object.is_atom_cluster_relation_class_type());

    let object = object.try_into_atom_cluster_relation()
        .expect("Should be able to convert to `AtomClusterRelation` when the object class type is `AtomClusterRelation`");

    assert_eq!(object.ui().as_str(), "R147232259");
    assert!(!object.suppressible());
    assert!(!object.obsolete());
    assert_eq!(object.source_ui(), None);
    assert_eq!(object.root_source().as_str(), "LNC");
    assert_eq!(object.group_id(), None);
    assert_eq!(object.attribute_count(), 0);
    assert_eq!(object.relation_label().as_str(), "CHD");
    assert_eq!(object.additional_relation_label(), None);
    assert_eq!(
        object.related_id_name().as_str(),
        "Patient Health Questionnaire (PHQ)"
    );

    mock.assert_async().await;
    Ok(())
}
