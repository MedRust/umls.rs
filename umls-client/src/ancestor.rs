//! Encapsulates the fetch UMLS ancestors.
//!
//! The module allows fetching UMLS atom ancestors and source-asserted concept ancestors.
use std::marker::PhantomData;

#[cfg(feature = "reqwest")]
use crate::dto::batch::BatchError;

#[cfg(feature = "reqwest")]
use crate::{
    config,
    core::aui::Aui,
    dto::{self, atom::AtomResponse, batch::Batch, source::SourceConcept},
    search::Response,
    types,
};
use umls_http::WithoutClient;

#[cfg(feature = "reqwest")]
use umls_http::reqwest::Client;

#[cfg(feature = "reqwest")]
use umls_util::{Content, Page};
#[cfg(feature = "reqwest")]
use url::Url;

/// Represents ancestor implementation errors.
#[cfg(feature = "reqwest")]
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Represents HTTP client error.
    #[error("Client error: {0}")]
    Client(#[source] umls_http::reqwest::Error),

    /// Represents validation error.
    #[error("Validation Error: {0}")]
    Validation(#[source] crate::core::url::validator::Error),
}

#[cfg(feature = "reqwest")]
impl From<crate::core::url::validator::Error> for Error {
    fn from(value: crate::core::url::validator::Error) -> Self {
        Self::Validation(value)
    }
}

#[cfg(feature = "reqwest")]
impl From<umls_http::reqwest::Error> for Error {
    fn from(value: umls_http::reqwest::Error) -> Self {
        Self::Client(value)
    }
}

/// Represents UMLS ancestors client.
#[derive(Debug, Clone)]
pub struct Ancestor<C, T, V> {
    client: C,
    value: V,
    _type: PhantomData<T>,
}

impl<C, T, V> Ancestor<C, T, V> {
    /// Returns client.
    pub fn client(&self) -> &C {
        &self.client
    }

    /// Returns value.
    pub fn value(&self) -> &V {
        &self.value
    }
}

impl<T, V> Ancestor<WithoutClient, T, V> {
    /// Creates new [`Ancestor`] object.
    pub fn new(value: V) -> Self {
        Self {
            client: WithoutClient,
            value,
            _type: PhantomData,
        }
    }

    /// Create new [`Ancestor`] object with specified client.
    pub fn with_client<C>(self, client: C) -> Ancestor<C, T, V> {
        Ancestor {
            client,
            value: self.value,
            _type: PhantomData,
        }
    }
}

impl<T> Ancestor<WithoutClient, T, url::Url> {
    /// Creates new url without query parameters.
    pub fn url_without_query_parameter(&self) -> url::Url {
        let mut url = self.value().clone();
        url.set_query(None);
        url
    }
}

#[cfg(feature = "reqwest")]
impl Ancestor<Client, types::Atom, Url> {
    /// Fetches atom ancestors for given [`Url`].
    ///
    /// # Errors
    /// - [`Error::Validation`]: URL validation failed.
    /// - [`Error::Client`]: The failed client request.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Page<Content<AtomResponse>>, Error> {
        umls_config
            .ancestor_url_validator::<types::Atom>(self.value())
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
impl Ancestor<Client, types::Atom, Aui> {
    /// Fetches atom ancestors for given given [`Aui`].
    ///
    /// # Errors
    /// - [`Error::Validation`]: URL validation failed.
    /// - [`Error::Client`]: The failed client request.
    ///
    /// # Panics
    /// When UMLS config base url is cannot be a base.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Page<Content<AtomResponse>>, Error> {
        let url = umls_config
            .ancestor_url::<types::Atom, _>(self.value())
            .url();

        Ancestor::<_, types::Atom, _>::new(url)
            .with_client(self.client)
            .fetch(umls_config)
            .await
    }
}

#[cfg(feature = "reqwest")]
impl Ancestor<Client, types::Atom, Batch<Aui>> {
    /// Fetches UMLS atom ancestors for given batch atom.
    ///
    /// # Errors
    /// - [`Error::Validation`]: URL validation failed.
    /// - [`Error::Client`]: The failed client request.
    ///
    /// # Panics
    /// When UMLS config base url is cannot be a base.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Response<Page<Content<AtomResponse>>, Self>, Error> {
        let url = umls_config
            .ancestor_url::<types::Atom, _>(self.value())
            .url();

        let body = Ancestor::<_, types::Atom, _>::new(url)
            .with_client(self.client.clone())
            .fetch(umls_config)
            .await?;

        Ok(Response::new(body, self))
    }
}

#[cfg(feature = "reqwest")]
impl Ancestor<Client, types::Source, Url> {
    /// Fetches UMLS atom ancestors for given URL.
    ///
    /// # Errors
    /// - [`Error::Validation`]: URL validation failed.
    /// - [`Error::Client`]: The failed client request.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Page<Content<dto::ancestor::Payload>>, Error> {
        umls_config
            .ancestor_url_validator::<types::Source>(self.value())
            .validate()?;

        let url = umls_config.authenticated_url(self.value);

        let body = self
            .client
            .fetch_page_content::<_, dto::ancestor::Payload>(url)
            .await?;

        Ok(body)
    }
}

#[cfg(feature = "reqwest")]
impl Ancestor<Client, types::Source, SourceConcept> {
    /// Fetches UMLS source-asserted concept ancestors.
    ///
    /// # Errors
    /// - [`Error::Validation`]: URL validation failed.
    /// - [`Error::Client`]: The failed client request.
    ///
    /// # Panics
    /// When UMLS config base url is cannot be a base.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Page<Content<dto::ancestor::Payload>>, Error> {
        let url = umls_config
            .ancestor_url::<types::Source, _>(self.value())
            .url();

        Ancestor::<_, types::Source, _>::new(url)
            .with_client(self.client)
            .fetch(umls_config)
            .await
    }
}

#[cfg(feature = "reqwest")]
impl Ancestor<Client, types::Source, Batch<SourceConcept>> {
    /// Fetches UMLS source-asserted concept ancestors.
    ///
    /// # Errors
    /// - [`Error::Validation`]: URL validation failed.
    /// - [`Error::Client`]: The failed client request.
    ///
    /// # Panics
    /// When UMLS config base url is cannot be a base.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Response<Page<Content<dto::ancestor::Payload>>, Self>, Error> {
        let url = umls_config
            .ancestor_url::<types::Source, _>(self.value())
            .url();

        let body = Ancestor::<_, types::Source, _>::new(url)
            .with_client(self.client.clone())
            .fetch(umls_config)
            .await?;

        Ok(Response::new(body, self))
    }
}

#[cfg(feature = "reqwest")]
impl<T, M, V> crate::pagination::Page<T, Ancestor<Client, M, Batch<V>>> {
    /// Consumes this page and returns a request for the next page.
    ///
    /// # Errors
    ///
    /// Returns [`BatchError::Overflow`] if the response indicates that no next
    /// page exists or if the page number cannot be incremented.
    pub fn next(mut self) -> Result<Ancestor<Client, M, Batch<V>>, BatchError> {
        if !self.has_next() {
            return Err(BatchError::Overflow);
        }

        self.client_mut().value.checked_next()?;

        Ok(self.client)
    }

    /// Consumes this page and returns a request for the previous page.
    ///
    /// # Errors
    ///
    /// Returns [`BatchError::NoPreviousPage`] when this is the first page or
    /// the page number otherwise cannot be decremented.
    pub fn previous(mut self) -> Result<Ancestor<Client, M, Batch<V>>, BatchError> {
        if !self.has_previous() {
            return Err(BatchError::NoPreviousPage);
        }

        self.client_mut().value.checked_previous()?;

        Ok(self.client)
    }
}
