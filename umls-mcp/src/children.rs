//! Retrieve UMLS children information.

use std::num::TryFromIntError;

use rmcp::schemars;
use secrecy::ExposeSecret;
use serde::Deserialize;
use umls_client::{
    core::aui::Aui,
    dto::{atom::AtomResponse, batch::Batch},
};
use umls_util::{Content, Page};

/// Represents
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Args {
    aui: String,
    /// One-based page number; defaults to 1.
    page: Option<u64>,
    /// Results per page, from 1 to 100; defaults to 25.
    page_size: Option<u64>,
}

/// Represents children errors.
#[derive(Debug, thiserror::Error)]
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

impl TryFrom<Args> for Batch<Aui> {
    type Error = Error;

    fn try_from(value: Args) -> Result<Self, Self::Error> {
        let aui = value.aui.parse::<Aui>()?;
        let page_number = value.page.unwrap_or(1).try_into()?;
        let page_size = value.page_size.unwrap_or(25).try_into()?;
        Ok(Batch::new(page_size, page_number, aui))
    }
}

impl From<Batch<Aui>> for Args {
    fn from(value: Batch<Aui>) -> Self {
        Args {
            aui: value.value().as_str().to_string(),
            page: Some(value.number().get()),
            page_size: Some(value.size().get()),
        }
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
