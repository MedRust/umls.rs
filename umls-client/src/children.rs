use std::marker::PhantomData;

use serde::{Deserialize, Serialize, Serializer};
#[cfg(feature = "reqwest")]
use umls_http::reqwest::Client;

use umls_http::WithoutClient;

#[cfg(feature = "reqwest")]
use umls_util::{Content, Page};

#[cfg(feature = "reqwest")]
use url::Url;

#[cfg(feature = "reqwest")]
use crate::dto::batch::BatchError;

#[cfg(feature = "reqwest")]
use crate::{
    config,
    core::aui::Aui,
    dto::{
        atom::AtomResponse,
        batch::Batch,
        source::{SourceAtomCluster, SourceConcept},
    },
    search::Response,
    types,
};

/// Represents Children error.
#[derive(Debug, thiserror::Error)]
#[cfg(feature = "reqwest")]
#[non_exhaustive]
pub enum Error {
    /// Represents client error.
    #[error("Client error: {0}")]
    Client(#[source] umls_http::reqwest::Error),

    /// Represents validation error.
    #[error("Validation error: {0}")]
    Validation(#[source] crate::core::url::validator::Error),
}

#[cfg(feature = "reqwest")]
impl From<crate::core::url::validator::Error> for Error {
    fn from(value: crate::core::url::validator::Error) -> Self {
        Error::Validation(value)
    }
}

#[cfg(feature = "reqwest")]
impl From<umls_http::reqwest::Error> for Error {
    fn from(value: umls_http::reqwest::Error) -> Self {
        Error::Client(value)
    }
}

/// A UMLS children client.
#[derive(Debug, Clone)]
pub struct Children<C, T, V> {
    client: C,
    value: V,
    _type: PhantomData<T>,
}

impl<C, T, V> Children<C, T, V> {
    /// Returns client object.
    pub fn client(&self) -> &C {
        &self.client
    }

    /// Returns the value.
    pub fn value(&self) -> &V {
        &self.value
    }
}

impl<T, V> Children<WithoutClient, T, V> {
    /// Create new instance of [`Children`] object.
    pub fn new(value: V) -> Self {
        Self {
            client: WithoutClient,
            value,
            _type: PhantomData,
        }
    }

    /// Changes the client.
    pub fn with_client<C>(self, client: C) -> Children<C, T, V> {
        Children {
            client,
            value: self.value,
            _type: PhantomData,
        }
    }
}

impl<T> Children<WithoutClient, T, url::Url> {
    /// Creates new url without query parameters.
    pub fn url_without_query_parameter(&self) -> url::Url {
        let mut url = self.value().clone();
        url.set_query(None);
        url
    }
}

impl<'de, T> Deserialize<'de> for Children<WithoutClient, T, url::Url> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        url::Url::deserialize(deserializer).map(Children::new)
    }
}

impl<T> Serialize for Children<WithoutClient, T, url::Url> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.value().serialize(serializer)
    }
}

#[cfg(feature = "reqwest")]
impl Children<Client, types::Atom, Url> {
    /// Fetch umls children for given Url.
    ///
    ///  The method is responsible to validate, authenticate url, send request and processing of
    ///  response.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Page<Content<AtomResponse>>, Error> {
        umls_config
            .children_url_validator::<types::Atom>(self.value())
            .validate()?;

        let url = umls_config.authenticated_url(self.value);

        let body = self
            .client
            .fetch_page_content::<_, AtomResponse>(url)
            .await?;

        Ok(body)
    }
}

#[cfg(feature = "reqwest")]
impl Children<Client, types::Atom, Batch<Aui>> {
    /// Fetches UMLS atom children for given value.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Response<Page<Content<AtomResponse>>, Self>, Error> {
        let url = umls_config.children_url(self.value()).url();

        let body = Children::<_, types::Atom, _>::new(url)
            .with_client(self.client.clone())
            .fetch(umls_config)
            .await?;

        Ok(Response::new(body, self))
    }
}

#[cfg(feature = "reqwest")]
impl Children<Client, types::Atom, Aui> {
    /// Fetches UMLS atom children for given value.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Page<Content<AtomResponse>>, Error> {
        let url = umls_config
            .children_url::<types::Atom, _>(self.value())
            .url();

        let body = Children::<_, types::Atom, _>::new(url)
            .with_client(self.client.clone())
            .fetch(umls_config)
            .await?;

        Ok(body)
    }
}

#[cfg(feature = "reqwest")]
impl Children<Client, types::Source, Url> {
    /// Fetches UMLS source-asserted children for given url.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Page<Content<SourceAtomCluster>>, Error> {
        umls_config
            .children_url_validator::<types::Source>(self.value())
            .validate()?;

        let url = umls_config.authenticated_url(self.value);

        let body = self
            .client
            .fetch_page_content::<_, SourceAtomCluster>(url)
            .await?;

        Ok(body)
    }
}

#[cfg(feature = "reqwest")]
impl Children<Client, types::Source, SourceConcept> {
    /// Fetches UMLS source-asserted children for given value.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Page<Content<SourceAtomCluster>>, Error> {
        let url = umls_config
            .children_url::<types::Source, _>(self.value())
            .url();

        Children::<_, types::Source, _>::new(url)
            .with_client(self.client)
            .fetch(umls_config)
            .await
    }
}

#[cfg(feature = "reqwest")]
impl Children<Client, types::Source, Batch<SourceConcept>> {
    /// Fetches UMLS source-asserted children for given value.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Response<Page<Content<SourceAtomCluster>>, Self>, Error> {
        let url = umls_config
            .children_url::<types::Source, _>(self.value())
            .url();

        let body = Children::<_, types::Source, _>::new(url)
            .with_client(self.client.clone())
            .fetch(umls_config)
            .await?;

        let response = Response::new(body, self);
        Ok(response)
    }
}

#[cfg(feature = "reqwest")]
impl<T, M, S> crate::search::Page<T, Children<Client, M, Batch<S>>> {
    /// Consumes this page and return a request for the next page.
    ///
    /// # Errors
    /// Returns [`BatchError::Overflow`] if the response indicates that no next page exists or if
    /// the page number cannot be incremented.
    pub fn next(mut self) -> Result<Children<Client, M, Batch<S>>, BatchError> {
        if !self.has_next() {
            return Err(BatchError::Overflow);
        }

        self.client_mut().value.checked_next()?;

        Ok(self.client)
    }

    /// Consumes this page and return a request for previous page.
    ///
    /// # Errors
    /// Returns [`BatchError::NoPreviousPage`] when this is first page or the page number otherwise
    /// cannot be decremented.
    pub fn previous(mut self) -> Result<Children<Client, M, Batch<S>>, BatchError> {
        if !self.has_previous() {
            return Err(BatchError::NoPreviousPage);
        }

        self.client_mut().value.checked_previous()?;

        Ok(self.client)
    }
}
