//! Retrieve UMLS children information.

use std::num::TryFromIntError;

use secrecy::ExposeSecret;
use umls_client::{
    core::aui::Aui,
    dto::{atom::AtomResponse, batch::Batch, source::SourceConcept},
};
use umls_util::{Content, Page};

/// Represents children errors.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Represents AUI parser error.
    #[error("AUI parser error: {0}")]
    Aui(#[source] umls_client::core::aui::Error),

    /// Represents integer conversion error.
    #[error("Integer parser error: {0}")]
    Number(#[source] TryFromIntError),

    /// Represents http client error.
    #[error("HTTP error: {0}")]
    Client(#[source] umls_http::reqwest::Error),

    /// Represents URL parser error.
    #[error("Url parser error: {0}")]
    Url(#[source] url::ParseError),

    /// The base url cannot be a base.
    #[error("Url Error: Cannot be a base")]
    CannotBeABase,
}

impl From<umls_client::core::aui::Error> for Error {
    fn from(value: umls_client::core::aui::Error) -> Self {
        Error::Aui(value)
    }
}

impl From<TryFromIntError> for Error {
    fn from(value: TryFromIntError) -> Self {
        Error::Number(value)
    }
}

impl From<umls_http::reqwest::Error> for Error {
    fn from(value: umls_http::reqwest::Error) -> Self {
        Error::Client(value)
    }
}

impl From<url::ParseError> for Error {
    fn from(value: url::ParseError) -> Self {
        Error::Url(value)
    }
}

/// Retrieve UMLS atom children.
pub async fn fetch_atom_children(
    client: umls_http::reqwest::Client,
    umls_config: &umls_client::config::Config,
    config: Batch<Aui>,
) -> Result<Page<Content<AtomResponse>>, Error> {
    let mut url = umls_config.base_url().clone();

    url.path_segments_mut()
        .map_err(|_| Error::CannotBeABase)?
        .pop_if_empty()
        .push("content")
        .push(&umls_config.version().as_str())
        .push("AUI")
        .push(config.value().as_str())
        .push("children");

    url.query_pairs_mut()
        .append_pair("apiKey", umls_config.api_key().expose_secret())
        .append_pair("pageSize", &config.size().get().to_string())
        .append_pair("pageNumber", &config.number().get().to_string())
        .finish();

    let response = client.fetch_page_content::<_, AtomResponse>(url).await?;

    Ok(response)
}

/// Retrieve UMLS source-asserted concept children.
pub async fn fetch_source_concept_children(
    client: umls_http::reqwest::Client,
    umls_config: &umls_client::config::Config,
    source_concept: SourceConcept,
) -> Result<serde_json::Value, Error> {
    let config = Batch::new(25.try_into()?, 1.try_into()?, source_concept);
    fetch_source_concept_children_in_batches(client, umls_config, config)
        .await
        .map(|x| x.into_content())
}

/// Retrieve UMLS source-asserted concept children.
pub async fn fetch_source_concept_children_in_batches(
    client: umls_http::reqwest::Client,
    umls_config: &umls_client::config::Config,
    config: Batch<SourceConcept>,
) -> Result<Page<serde_json::Value>, Error> {
    let mut url = umls_config.base_url().clone();

    url.path_segments_mut()
        .map_err(|_| Error::CannotBeABase)?
        .pop_if_empty()
        .push("content")
        .push(&umls_config.version().as_str())
        .push("source")
        .push(config.value().source().as_str())
        .push(config.value().code().as_str())
        .push("children");

    url.query_pairs_mut()
        .append_pair("apiKey", umls_config.api_key().expose_secret())
        .append_pair("pageSize", &config.size().get().to_string())
        .append_pair("pageNumber", &config.number().get().to_string())
        .finish();

    let result = client.fetch_page::<_, serde_json::Value>(url).await;

    let response = result?;

    Ok(response)
}
