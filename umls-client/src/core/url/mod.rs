//! UMLS endpoint URL construction and validation.
//!
//! This module provides typed URL builders and validators for UMLS REST resources,
//! including concept information, atoms, definitions, relations, and parents.
//! Builders and validators are typically constructed via helper methods on
//! [`Config`](crate::config::Config).
//!
//! Submodules:
//! - [`validator`](crate::core::url::validator): URL validation logic ensuring safety before HTTP transport.
//!
//! # Example
//!
//! ```
//! use umls_client::{config::Config, core::cui::Cui};
//!
//! let config = Config::builder("test-api-key").build()?;
//! let cui = Cui::new("C0010200")?;
//! let url = config.info_url::<umls_client::types::Concept, _>(cui).url();
//! assert!(url.as_str().contains("C0010200"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use crate::{
    dto,
    search::core::{DEFAULT_PAGE_NUMBER, DEFAULT_PAGE_SIZE},
    types,
};
use std::marker::PhantomData;

/// URL validator objects.
pub mod validator;

use crate::{
    atom,
    config::Config,
    core::{aui::Aui, cui::Cui},
    definition,
};

#[cfg(feature = "reqwest")]
use crate::{dto::batch, relation};

use crate::dto::source::SourceConcept;

use crate::dto::batch::Batch;

/// Represents info url.
#[derive(Debug, Clone)]
pub struct Info<'a, T, V> {
    _type: PhantomData<T>,
    config: &'a Config,
    value: V,
}

impl<'a, T, V> Info<'a, T, V> {
    /// Create [`Info`] object.
    pub fn new(config: &'a Config, value: V) -> Self {
        Self {
            _type: PhantomData,
            config,
            value,
        }
    }

    /// Returns UMLS configuration.
    pub fn config(&self) -> &'a Config {
        self.config
    }

    /// Returns value.
    pub fn value(&self) -> &V {
        &self.value
    }
}

impl<'a> Info<'a, types::Concept, Cui> {
    /// Returns the concept info url.
    pub fn url(&self) -> url::Url {
        let version = self.config().version().as_str().to_string();
        let mut url = self.config().base_url().clone();

        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("CUI")
            .push(self.value.as_str());

        self.config().authenticated_url(url)
    }
}

impl<'a> Info<'a, types::Atom, &Aui> {
    /// Returns atom info url.
    pub fn url(&self) -> url::Url {
        let version = self.config().version().as_str().to_string();
        let aui = self.value.as_str();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("AUI")
            .push(aui);

        self.config().authenticated_url(url)
    }
}

impl<'a> Info<'a, types::Source, &dto::source::SourceConcept> {
    /// Returns source-asserted concept info url.
    pub fn url(&self) -> url::Url {
        let version = self.config().version().as_str().to_string();
        let source = self.value().source().as_str();
        let code = self.value().code().as_str();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("source")
            .push(source)
            .push(code);

        url
    }
}

/// Represents atom urlconstruction builder.
pub struct Atom<'a, T, O, V> {
    _type: PhantomData<T>,
    _option: PhantomData<O>,
    config: &'a Config,
    value: V,
}

impl<'a, T, O, V> Atom<'a, T, O, V> {
    /// Create [`Atom`] object.
    pub fn new(config: &'a Config, value: V) -> Self {
        Atom {
            _type: PhantomData,
            config,
            value,
            _option: PhantomData,
        }
    }

    /// Returns UMLS configuration.
    pub fn config(&self) -> &'a Config {
        self.config
    }

    /// Returns value.
    pub fn value(&self) -> &V {
        &self.value
    }
}

impl<'a> Atom<'a, types::Concept, types::atom::All, Cui> {
    /// Returns concept atoms url.
    pub fn url(&self) -> url::Url {
        let version = self.config().version().as_str().to_string();
        let cui = self.value().as_str();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("CUI")
            .push(cui)
            .push("atoms");

        self.config().authenticated_url(url)
    }
}

impl<'a> Atom<'a, types::Concept, types::atom::Preferred, Cui> {
    /// Returns preferred atom for concept url.
    pub fn url(&self) -> url::Url {
        let version = self.config().version().as_str().to_string();
        let cui = self.value().as_str();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("CUI")
            .push(cui)
            .push("atoms")
            .push("preferred");

        self.config().authenticated_url(url)
    }
}

impl<'a> Atom<'a, types::Concept, types::atom::All, &Batch<atom::Config<Cui>>> {
    /// Returns all atoms for concept url.
    pub fn url(&self) -> url::Url {
        let source_vocabularies_params = self
            .value
            .value()
            .source_vocabularies()
            .iter()
            .map(|x| x.as_ref())
            .collect::<Vec<&str>>()
            .join(",");

        let tty_params = self
            .value
            .value()
            .term_types()
            .iter()
            .map(|x| x.as_ref())
            .collect::<Vec<&str>>()
            .join(",");

        let include_obsolete = self.value.value().is_include_obsolete();
        let include_suppressible = self.value.value().is_include_suppressible();

        let page_number = self.value.number();
        let page_size = self.value.size();
        let language = self
            .value
            .value()
            .language()
            .map(|x| x.as_str())
            .unwrap_or("");

        let version = self.config().version().as_str().to_string();
        let cui = self.value().value().value().as_str();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("CUI")
            .push(cui)
            .push("atoms");

        url.query_pairs_mut()
            .clear()
            .append_pair("sabs", &source_vocabularies_params)
            .append_pair("ttys", &tty_params)
            .append_pair("language", language)
            .append_pair("includeObsolete", &include_obsolete.to_string())
            .append_pair("includeSuppressible", &include_suppressible.to_string())
            .append_pair("pageNumber", &page_number.to_string())
            .append_pair("pageSize", &page_size.to_string())
            .finish();

        self.config().authenticated_url(url)
    }
}

/// Represents definitions url.
pub struct Definition<'a, T, V> {
    _type: PhantomData<T>,
    config: &'a Config,
    value: V,
}

impl<'a, T, V> Definition<'a, T, V> {
    /// Create [`Definition`] object.
    pub fn new(config: &'a Config, value: V) -> Self {
        Self {
            _type: PhantomData,
            config,
            value,
        }
    }

    /// Returns value.
    pub fn value(&self) -> &V {
        &self.value
    }

    /// Returns configuration.
    pub fn config(&self) -> &'a Config {
        self.config
    }
}

impl<'a> Definition<'a, types::Concept, Cui> {
    /// Returns concept definitions url.
    pub fn url(&self) -> url::Url {
        let version = self.config().version().to_string();
        let cui = self.value().as_str();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("CUI")
            .push(cui)
            .push("definitions");

        self.config().authenticated_url(url)
    }
}

impl<'a> Definition<'a, types::Concept, &Batch<definition::Config>> {
    /// Returns concept definitions url.
    pub fn url(&self) -> url::Url {
        let sabs = self
            .value
            .value()
            .source_vocabularies()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let version = self.config().version().to_string();
        let cui = self.value().value().cui().as_str();
        let page_size = self.value().size().to_string();
        let page_number = self.value().number().to_string();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("CUI")
            .push(cui)
            .push("definitions");

        url.query_pairs_mut()
            .append_pair("sabs", &sabs)
            .append_pair("pageSize", &page_size)
            .append_pair("pageNumber", &page_number)
            .finish();

        self.config().authenticated_url(url)
    }
}

impl<'a> Definition<'a, types::Concept, &definition::Config> {
    /// Returns concept definitions url.
    pub fn url(&self) -> url::Url {
        let sabs = self
            .value()
            .source_vocabularies()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let version = self.config().version().to_string();
        let cui = self.value().cui().as_str();
        let page_size = crate::search::core::DEFAULT_PAGE_SIZE.to_string();
        let page_number = crate::search::core::DEFAULT_PAGE_NUMBER.to_string();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("CUI")
            .push(cui)
            .push("definitions");

        url.query_pairs_mut()
            .append_pair("sabs", &sabs)
            .append_pair("pageSize", &page_size)
            .append_pair("pageNumber", &page_number)
            .finish();

        self.config().authenticated_url(url)
    }
}

/// Represents relations url.
pub struct Relation<'a, T, V> {
    _type: PhantomData<T>,
    config: &'a Config,
    value: V,
}

impl<'a, T, V> Relation<'a, T, V> {
    /// Return new instance of [`Relation`].
    pub fn new(config: &'a Config, value: V) -> Self {
        Self {
            _type: PhantomData,
            config,
            value,
        }
    }

    /// Returns umls configuration.
    pub fn config(&self) -> &'a Config {
        self.config
    }

    /// Returns value.
    pub fn value(&self) -> &V {
        &self.value
    }
}

impl<'a> Relation<'a, types::Concept, Cui> {
    /// Returns relations definitions.
    pub fn url(&self) -> url::Url {
        let version = self.config().version().to_string();
        let cui = self.value().as_str();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("CUI")
            .push(cui)
            .push("relations");

        self.config().authenticated_url(url)
    }
}

#[cfg(feature = "reqwest")]
impl<'a> Relation<'a, types::Concept, &relation::config::Config<Cui>> {
    /// Returns concept relations for relation configuration.
    pub fn url(&self) -> url::Url {
        let labels = self
            .value()
            .labels()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let additional_lables = self
            .value()
            .additional_labels()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let source_vocabularies = self
            .value()
            .source_vocabularies()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let include_obsolete = self.value().include_obsolete().to_string();
        let include_suppressible = self.value().include_suppressible().to_string();
        let page_size = crate::search::core::DEFAULT_PAGE_SIZE.to_string();
        let page_number = crate::search::core::DEFAULT_PAGE_NUMBER.to_string();

        let version = self.config().version().to_string();
        let cui = self.value().target().as_str();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("CUI")
            .push(cui)
            .push("relations");

        url.query_pairs_mut()
            .append_pair("includeRelationLabels", &labels)
            .append_pair("includeAdditionalRelationLabels", &additional_lables)
            .append_pair("sabs", &source_vocabularies)
            .append_pair("includeObsolete", &include_obsolete)
            .append_pair("includeSuppressible", &include_suppressible)
            .append_pair("pageSize", &page_size)
            .append_pair("pageNumber", &page_number)
            .finish();

        self.config().authenticated_url(url)
    }
}

#[cfg(feature = "reqwest")]
impl<'a> Relation<'a, types::Concept, &Batch<relation::config::Config<Cui>>> {
    /// Returns concept relations for configuration with batches.
    pub fn url(&self) -> url::Url {
        let labels = self
            .value()
            .value()
            .labels()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let additional_lables = self
            .value()
            .value()
            .additional_labels()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let source_vocabularies = self
            .value()
            .value()
            .source_vocabularies()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let include_obsolete = self.value().value().include_obsolete().to_string();
        let include_suppressible = self.value().value().include_suppressible().to_string();
        let page_size = self.value().size().to_string();
        let page_number = self.value().number().to_string();

        let version = self.config().version().to_string();
        let cui = self.value().value().target().as_str();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("CUI")
            .push(cui)
            .push("relations");

        url.query_pairs_mut()
            .append_pair("includeRelationLabels", &labels)
            .append_pair("includeAdditionalRelationLabels", &additional_lables)
            .append_pair("sabs", &source_vocabularies)
            .append_pair("includeObsolete", &include_obsolete)
            .append_pair("includeSuppressible", &include_suppressible)
            .append_pair("pageSize", &page_size)
            .append_pair("pageNumber", &page_number)
            .finish();

        self.config().authenticated_url(url)
    }
}

#[cfg(feature = "reqwest")]
impl<'a> Relation<'a, types::Source, &relation::config::Config<SourceConcept>> {
    /// Returns source-asserted relations for given configuration.
    ///
    /// The method set default `pageSize` and `pageNumber` to [`DEFAULT_PAGE_SIZE`] and
    /// [`DEFAULT_PAGE_NUMBER`]. The method also add the `apiKey`.
    pub fn url(&self) -> url::Url {
        let labels = self
            .value()
            .labels()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let additional_lables = self
            .value()
            .additional_labels()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let include_obsolete = self.value().include_obsolete().to_string();
        let include_suppressible = self.value().include_suppressible().to_string();
        let page_size = DEFAULT_PAGE_SIZE.to_string();
        let page_number = DEFAULT_PAGE_NUMBER.to_string();

        let version = self.config().version().to_string();
        let sab = self.value().target().source().as_str();
        let code = self.value().target().code().as_str();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("source")
            .push(sab)
            .push(code)
            .push("relations");

        url.query_pairs_mut()
            .append_pair("includeRelationLabels", &labels)
            .append_pair("includeAdditionalRelationLabels", &additional_lables)
            .append_pair("includeObsolete", &include_obsolete)
            .append_pair("includeSuppressible", &include_suppressible)
            .append_pair("pageSize", &page_size)
            .append_pair("pageNumber", &page_number)
            .finish();

        self.config().authenticated_url(url)
    }
}

#[cfg(feature = "reqwest")]
impl<'a> Relation<'a, types::Source, &batch::Batch<relation::config::Config<SourceConcept>>> {
    /// Returns source-asserted relations for given batch configuration.
    pub fn url(&self) -> url::Url {
        let labels = self
            .value()
            .value()
            .labels()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let additional_lables = self
            .value()
            .value()
            .additional_labels()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let include_obsolete = self.value().value().include_obsolete().to_string();
        let include_suppressible = self.value().value().include_suppressible().to_string();
        let page_size = self.value().size().to_string();
        let page_number = self.value().number().to_string();

        let version = self.config().version().to_string();
        let sab = self.value().value().target().source().as_str();
        let code = self.value().value().target().code().as_str();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("source")
            .push(sab)
            .push(code)
            .push("relations");

        url.query_pairs_mut()
            .append_pair("includeRelationLabels", &labels)
            .append_pair("includeAdditionalRelationLabels", &additional_lables)
            .append_pair("includeObsolete", &include_obsolete)
            .append_pair("includeSuppressible", &include_suppressible)
            .append_pair("pageSize", &page_size)
            .append_pair("pageNumber", &page_number)
            .finish();

        self.config().authenticated_url(url)
    }
}

#[cfg(feature = "reqwest")]
impl<'a> Relation<'a, types::Source, &SourceConcept> {
    /// Return source-asserted relations for given source concept.
    ///
    /// The method sets page size and number to [`DEFAULT_PAGE_SIZE`] and [`DEFAULT_PAGE_NUMBER`]
    /// and set api key.
    pub fn url(&self) -> url::Url {
        let version = self.config().version().to_string();
        let sab = self.value().source().as_str();
        let code = self.value().code().as_str();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("source")
            .push(sab)
            .push(code)
            .push("relations");

        let page_size = DEFAULT_PAGE_SIZE.to_string();
        let page_number = DEFAULT_PAGE_NUMBER.to_string();

        url.query_pairs_mut()
            .append_pair("pageSize", &page_size)
            .append_pair("pageNumber", &page_number)
            .finish();

        self.config().authenticated_url(url)
    }
}

/// Represents parent url.
pub struct Parent<'a, T, V> {
    _type: PhantomData<T>,
    config: &'a Config,
    value: V,
}

impl<'a, T, V> Parent<'a, T, V> {
    /// Returns new instance of [`Parent`].
    pub fn new(config: &'a Config, value: V) -> Self {
        Self {
            _type: PhantomData,
            config,
            value,
        }
    }

    /// Returns configuration.
    pub fn config(&self) -> &'a Config {
        self.config
    }

    /// Returns value.
    pub fn value(&self) -> &V {
        &self.value
    }
}

impl<'a> Parent<'a, types::Atom, Aui> {
    /// Returns atom parents url.
    pub fn url(&self) -> url::Url {
        let version = self.config().version().to_string();
        let aui = self.value().as_str();
        let page_size = crate::search::core::DEFAULT_PAGE_SIZE.to_string();
        let page_number = crate::search::core::DEFAULT_PAGE_NUMBER.to_string();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("AUI")
            .push(aui)
            .push("parents");

        url.query_pairs_mut()
            .append_pair("pageSize", &page_size)
            .append_pair("pageNumber", &page_number)
            .finish();

        self.config().authenticated_url(url)
    }
}

impl<'a> Parent<'a, types::Atom, &Batch<Aui>> {
    /// Returns atom parents in batches url.
    pub fn url(&self) -> url::Url {
        let version = self.config().version().to_string();
        let aui = self.value().value().as_str();
        let page_size = self.value().size().to_string();
        let page_number = self.value().number().to_string();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("AUI")
            .push(aui)
            .push("parents");

        url.query_pairs_mut()
            .append_pair("pageSize", &page_size)
            .append_pair("pageNumber", &page_number)
            .finish();

        self.config().authenticated_url(url)
    }
}

#[cfg(feature = "reqwest")]
impl<'a> Parent<'a, types::Source, SourceConcept> {
    /// Returns a source-asserted parent url.
    pub fn url(&self) -> url::Url {
        let version = self.config().version().to_string();
        let source = self.value().source().as_str();
        let code = self.value().code().as_str();
        let page_number = crate::search::core::DEFAULT_PAGE_NUMBER.to_string();
        let page_size = crate::search::core::DEFAULT_PAGE_SIZE.to_string();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("source")
            .push(source)
            .push(code)
            .push("parents");

        url.query_pairs_mut()
            .append_pair("pageSize", &page_size)
            .append_pair("pageNumber", &page_number)
            .finish();

        self.config().authenticated_url(url)
    }
}

#[cfg(feature = "reqwest")]
impl<'a> Parent<'a, types::Source, &Batch<SourceConcept>> {
    /// Returns a source-asserted concept in batches url.
    pub fn url(&self) -> url::Url {
        let version = self.config().version().to_string();
        let source = self.value().value().source().as_str();
        let code = self.value().value().code().as_str();
        let page_number = self.value().number().to_string();
        let page_size = self.value().size().to_string();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&version)
            .push("source")
            .push(source)
            .push(code)
            .push("parents");

        url.query_pairs_mut()
            .append_pair("pageSize", &page_size)
            .append_pair("pageNumber", &page_number)
            .finish();

        self.config().authenticated_url(url)
    }
}

/// Represents UMLS search url builder.
pub struct Search<'a, V> {
    config: &'a Config,
    value: V,
}

impl<'a, V> Search<'a, V> {
    /// Returns new instalce of [`Search`].
    pub fn new(config: &'a Config, value: V) -> Self {
        Self { config, value }
    }

    /// Returns UMLS configuration.
    pub fn config(&self) -> &'a Config {
        self.config
    }

    /// Returns a value.
    pub fn value(&self) -> &V {
        &self.value
    }
}

impl<'a>
    Search<'a, &crate::dto::search::concept::Config<crate::dto::search::partial_search::NoPartial>>
{
    /// Returns a search url.
    pub fn url(&self) -> url::Url {
        let source_vocabularies_params = self
            .value()
            .source_vocabularies()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let semantic_types_params = self
            .value()
            .semantic_types()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join("|");

        let semantic_groups_params = self
            .value()
            .semantic_groups()
            .iter()
            .map(|x| x.as_ref())
            .collect::<Vec<&str>>()
            .join(",");

        let version = self.config().version().to_string();
        let term = self.value().input().text().as_str();
        let input_type = self.value().input().input_type();
        let include_obsolete = self.value().include_obsolete().to_string();
        let include_suppressible = self.value().include_suppressible().to_string();
        let return_id_type = "concept";
        let search_type = self.value().search_type();
        let search_type = search_type.as_str();
        let partial_search = false.to_string();
        let page_number = DEFAULT_PAGE_NUMBER.get().to_string();
        let page_size = DEFAULT_PAGE_SIZE.get().to_string();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("search")
            .push(&version);

        url.query_pairs_mut()
            .append_pair("string", term)
            .append_pair("inputType", input_type)
            .append_pair("includeObsolete", &include_obsolete)
            .append_pair("includeSuppressible", &include_suppressible)
            .append_pair("returnIdType", return_id_type)
            .append_pair("sabs", &source_vocabularies_params)
            .append_pair("searchType", search_type)
            .append_pair("semanticTypes", &semantic_types_params)
            .append_pair("semanticGroups", &semantic_groups_params)
            .append_pair("partialSearch", &partial_search)
            .append_pair("pageSize", &page_size)
            .append_pair("pageNumber", &page_number)
            .finish();

        self.config().authenticated_url(url)
    }
}

impl<'a>
    Search<
        'a,
        &dto::batch::Batch<
            crate::dto::search::concept::Config<crate::dto::search::partial_search::NoPartial>,
        >,
    >
{
    /// Returns a search url.
    pub fn url(&self) -> url::Url {
        let source_vocabularies_params = self
            .value()
            .value()
            .source_vocabularies()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join(",");

        let semantic_types_params = self
            .value()
            .value()
            .semantic_types()
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<&str>>()
            .join("|");

        let semantic_groups_params = self
            .value()
            .value()
            .semantic_groups()
            .iter()
            .map(|x| x.as_ref())
            .collect::<Vec<&str>>()
            .join(",");

        let version = self.config().version().to_string();
        let term = self.value().value().input().text().as_str();
        let input_type = self.value().value().input().input_type();
        let include_obsolete = self.value().value().include_obsolete().to_string();
        let include_suppressible = self.value().value().include_suppressible().to_string();
        let return_id_type = "concept";
        let search_type = self.value().value().search_type();
        let search_type = search_type.as_str();
        let partial_search = false.to_string();
        let page_number = self.value().number().to_string();
        let page_size = self.value().size().to_string();

        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("search")
            .push(&version);

        url.query_pairs_mut()
            .append_pair("string", term)
            .append_pair("inputType", input_type)
            .append_pair("includeObsolete", &include_obsolete)
            .append_pair("includeSuppressible", &include_suppressible)
            .append_pair("returnIdType", return_id_type)
            .append_pair("sabs", &source_vocabularies_params)
            .append_pair("searchType", search_type)
            .append_pair("semanticTypes", &semantic_types_params)
            .append_pair("semanticGroups", &semantic_groups_params)
            .append_pair("partialSearch", &partial_search)
            .append_pair("pageSize", &page_size)
            .append_pair("pageNumber", &page_number)
            .finish();

        self.config().authenticated_url(url)
    }
}

/// Represents UMLS children url builder.
pub struct Children<'a, T, V> {
    _type: PhantomData<T>,
    config: &'a Config,
    value: V,
}

impl<'a, T, V> Children<'a, T, V> {
    /// Returns new instance of [`Children`].
    pub fn new(config: &'a Config, value: V) -> Self {
        Self {
            _type: PhantomData,
            config,
            value,
        }
    }

    /// Returns UMLS configuration.
    pub fn config(&self) -> &'a Config {
        self.config
    }

    /// Returns a value.
    pub fn value(&self) -> &V {
        &self.value
    }
}

impl<'a> Children<'a, types::Atom, &Batch<Aui>> {
    /// Returns a atom children url.
    ///
    /// # Panic
    /// The method panic when [`Config::base_url`] is cannot be a base.
    pub fn url(&self) -> url::Url {
        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&self.config().version().as_str())
            .push("AUI")
            .push(self.value().value().as_str())
            .push("children");

        url.query_pairs_mut()
            .append_pair("pageSize", &self.value().size().get().to_string())
            .append_pair("pageNumber", &self.value().number().get().to_string())
            .finish();

        url
    }
}

impl<'a> Children<'a, types::Atom, &Aui> {
    /// Returns a atom children url.
    pub fn url(&self) -> url::Url {
        let batch = Batch::new(DEFAULT_PAGE_SIZE, DEFAULT_PAGE_NUMBER, self.value.clone());
        Children::<types::Atom, _>::new(self.config(), &batch).url()
    }
}

impl<'a> Children<'a, types::Source, &SourceConcept> {
    /// Returns UMLS source-asserted children url.
    ///
    /// The query size and number should be is set to [`DEFAULT_PAGE_SIZE`] and
    /// [`DEFAULT_PAGE_NUMBER`].
    ///
    /// # Panic
    /// The method panic when [`Config::base_url`] is cannot be a base.
    pub fn url(&self) -> url::Url {
        let batch = Batch::new(DEFAULT_PAGE_SIZE, DEFAULT_PAGE_NUMBER, self.value.clone());
        Children::<types::Source, _>::new(self.config(), &batch).url()
    }
}

impl<'a> Children<'a, types::Source, &Batch<SourceConcept>> {
    /// Returns UMLS source-asserted children url.
    ///
    /// # Panic
    /// The method panic when [`Config::base_url`] is cannot be a base.
    pub fn url(&self) -> url::Url {
        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be base.")
            .pop_if_empty()
            .push("content")
            .push(&self.config().version().as_str())
            .push("source")
            .push(self.value().value().source().as_str())
            .push(self.value().value().code().as_str())
            .push("children");

        url.query_pairs_mut()
            .append_pair("pageSize", &self.value().size().to_string())
            .append_pair("pageNumber", &self.value().number().to_string())
            .finish();

        url
    }
}

/// Represents UMLS ancestors url builder.
pub struct Ancestor<'a, T, V> {
    value: V,
    _type: PhantomData<T>,
    config: &'a Config,
}

impl<'a, T, V> Ancestor<'a, T, V> {
    /// Creates new [`Ancestor`] object.
    pub fn new(value: V, config: &'a Config) -> Self {
        Self {
            value,
            _type: PhantomData,
            config,
        }
    }

    /// Returns value.
    pub fn value(&self) -> &V {
        &self.value
    }

    /// Returns UMLS configuration.
    pub fn config(&self) -> &'a Config {
        self.config
    }
}

impl<'a> Ancestor<'a, types::Atom, &Aui> {
    /// Returns atom ancestors url for given [`Aui`].
    ///
    /// The method sets page size and number to [`DEFAULT_PAGE_SIZE`] and
    /// [`DEFAULT_PAGE_NUMBER`].
    ///
    /// # Panic
    /// The method panic when the [`Config::base_url`] is cannot be a base.
    pub fn url(&self) -> url::Url {
        let value = Batch::new(DEFAULT_PAGE_SIZE, DEFAULT_PAGE_NUMBER, self.value.clone());
        Ancestor::new(&value, self.config()).url()
    }
}

impl<'a> Ancestor<'a, types::Atom, &Batch<Aui>> {
    /// Returns atom ancestors url for given value.
    ///
    /// # Panic
    /// The method panic when the [`Config::base_url`] is cannot be a base.
    pub fn url(&self) -> url::Url {
        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base.")
            .pop_if_empty()
            .push("content")
            .push(&self.config().version().as_str())
            .push("AUI")
            .push(self.value().value().as_str())
            .push("ancestors");

        url.query_pairs_mut()
            .append_pair("pageSize", &self.value().size().to_string())
            .append_pair("pageNumber", &self.value().number().to_string())
            .finish();

        url
    }
}

impl<'a> Ancestor<'a, types::Source, &SourceConcept> {
    /// Returns source-asserted ancestors url for given source concept.
    ///
    /// The method sets page size and number to [`DEFAULT_PAGE_SIZE`] and
    /// [`DEFAULT_PAGE_NUMBER`].
    ///
    /// # Panic
    /// The method panic when the [`Config::base_url`] is cannot be a base.
    pub fn url(&self) -> url::Url {
        let value = Batch::new(DEFAULT_PAGE_SIZE, DEFAULT_PAGE_NUMBER, self.value.clone());
        Ancestor::new(&value, self.config()).url()
    }
}

impl<'a> Ancestor<'a, types::Source, &Batch<SourceConcept>> {
    /// Returns source-asserted ancestors url for given batch source concept.
    ///
    /// # Panic
    /// The method panic when the [`Config::base_url`] is cannot be a base.
    pub fn url(&self) -> url::Url {
        let mut url = self.config().base_url().clone();
        url.path_segments_mut()
            .expect("The base url should be a base")
            .pop_if_empty()
            .push("content")
            .push(&self.config().version().as_str())
            .push("source")
            .push(self.value().value().source().as_str())
            .push(self.value().value().code().as_str())
            .push("ancestors");

        url.query_pairs_mut()
            .append_pair("pageSize", &self.value().size().to_string())
            .append_pair("pageNumber", &self.value().number().to_string())
            .finish();

        url
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use std::borrow::Cow;

    use crate::{
        atom, config,
        core::{
            aui::{self, Aui},
            cui,
        },
        definition,
        dto::batch::Batch,
    };

    #[cfg(feature = "reqwest")]
    use crate::relation;

    use crate::dto::source::SourceConcept;

    use super::{Atom, Info, Parent, Relation, types};

    #[test]
    fn construct_concept_info_uri_for_cui() -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;

        let uri = Info::<types::Concept, _>::new(&config, cui).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200");
        assert_eq!(uri.query(), Some("apiKey=some_api_key"));
        Ok(())
    }

    #[test]
    fn construct_atom_info_uri_for_aui() -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let aui: aui::Aui = "A8345234".parse()?;

        let uri = Info::<types::Atom, _>::new(&config, &aui).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/AUI/A8345234");
        assert_eq!(uri.query(), Some("apiKey=some_api_key"));
        Ok(())
    }

    #[test]
    fn construct_concept_atoms_uri_for_cui() -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;

        let uri = Atom::<types::Concept, types::atom::All, _>::new(&config, cui).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/atoms");
        assert_eq!(uri.query(), Some("apiKey=some_api_key"));
        Ok(())
    }

    #[test]
    fn construct_concept_preferred_atom_uri_for_cui() -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;

        let uri = Atom::<types::Concept, types::atom::Preferred, _>::new(&config, cui).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(
            uri.path(),
            "/rest/content/current/CUI/C0010200/atoms/preferred"
        );
        assert_eq!(uri.query(), Some("apiKey=some_api_key"));
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn assert_concept_atoms_query(
        url: &url::Url,
        sabs: &str,
        ttys: &str,
        language: &str,
        include_obsolete: &str,
        include_suppresible: &str,
        page_number: &str,
        page_size: &str,
        api_key: &str,
    ) {
        let mut query = url.query_pairs();
        assert_eq!(
            query.count(),
            8,
            "The concept atom query should contain 8 query parameters"
        );
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("sabs"), Cow::Borrowed(sabs)))
        );
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("ttys"), Cow::Borrowed(ttys)))
        );
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("language"), Cow::Borrowed(language)))
        );
        assert_eq!(
            query.next(),
            Some((
                Cow::Borrowed("includeObsolete"),
                Cow::Borrowed(include_obsolete)
            ))
        );
        assert_eq!(
            query.next(),
            Some((
                Cow::Borrowed("includeSuppressible"),
                Cow::Borrowed(include_suppresible)
            ))
        );
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("pageNumber"), Cow::Borrowed(page_number)))
        );
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("pageSize"), Cow::Borrowed(page_size)))
        );
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("apiKey"), Cow::Borrowed(api_key)))
        );
    }

    #[test]
    fn construct_concept_atoms_uri_with_batch_default_configuration()
    -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let batch = atom::Config::builder(cui).build();

        let uri = Atom::<types::Concept, types::atom::All, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/atoms");
        assert_concept_atoms_query(
            &uri,
            "",
            "",
            "",
            "false",
            "false",
            "1",
            "25",
            "some_api_key",
        );
        Ok(())
    }

    #[test]
    fn construct_concept_atoms_uri_with_single_sab() -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let batch = atom::Config::builder(cui)
            .try_add_source_vocabulary("SNOMEDCT_US")?
            .build();

        let uri = Atom::<types::Concept, types::atom::All, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/atoms");

        assert_concept_atoms_query(
            &uri,
            "SNOMEDCT_US",
            "",
            "",
            "false",
            "false",
            "1",
            "25",
            "some_api_key",
        );
        Ok(())
    }

    #[test]
    fn construct_concept_atoms_uri_with_single_multiple_sabs()
    -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let batch = atom::Config::builder(cui)
            .try_add_source_vocabulary("SNOMEDCT_US")?
            .try_add_source_vocabulary("MSH")?
            .build();

        let uri = Atom::<types::Concept, types::atom::All, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/atoms");

        assert_concept_atoms_query(
            &uri,
            "SNOMEDCT_US,MSH",
            "",
            "",
            "false",
            "false",
            "1",
            "25",
            "some_api_key",
        );
        Ok(())
    }

    #[test]
    fn construct_concept_atoms_uri_with_single_tty() -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let batch = atom::Config::builder(cui).try_add_term_type("PT")?.build();

        let uri = Atom::<types::Concept, types::atom::All, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/atoms");

        assert_concept_atoms_query(
            &uri,
            "",
            "PT",
            "",
            "false",
            "false",
            "1",
            "25",
            "some_api_key",
        );
        Ok(())
    }

    #[test]
    fn construct_concept_atoms_uri_with_multiple_ttys() -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let batch = atom::Config::builder(cui)
            .try_add_term_type("PT")?
            .try_add_term_type("FN")?
            .try_add_term_type("SY")?
            .build();

        let uri = Atom::<types::Concept, types::atom::All, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/atoms");

        assert_concept_atoms_query(
            &uri,
            "",
            "PT,FN,SY",
            "",
            "false",
            "false",
            "1",
            "25",
            "some_api_key",
        );
        Ok(())
    }

    #[test]
    fn construct_concept_atoms_uri_with_include_obsolete() -> Result<(), Box<dyn std::error::Error>>
    {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let batch = atom::Config::builder(cui)
            .should_include_obsolete(true)
            .build();

        let uri = Atom::<types::Concept, types::atom::All, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/atoms");

        assert_concept_atoms_query(&uri, "", "", "", "true", "false", "1", "25", "some_api_key");
        Ok(())
    }

    #[test]
    fn construct_concept_atoms_uri_with_include_suppressible()
    -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let batch = atom::Config::builder(cui)
            .should_include_suppressible(true)
            .build();

        let uri = Atom::<types::Concept, types::atom::All, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/atoms");

        assert_concept_atoms_query(&uri, "", "", "", "false", "true", "1", "25", "some_api_key");
        Ok(())
    }

    #[test]
    fn construct_concept_atoms_uri_with_different_page_size()
    -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let batch = atom::Config::builder(cui)
            .page_size(200.try_into()?)
            .build();

        let uri = Atom::<types::Concept, types::atom::All, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/atoms");

        assert_concept_atoms_query(
            &uri,
            "",
            "",
            "",
            "false",
            "false",
            "1",
            "200",
            "some_api_key",
        );
        Ok(())
    }

    #[test]
    fn construct_concept_atoms_uri_with_different_page_number()
    -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let batch = atom::Config::builder(cui)
            .page_number(30.try_into()?)
            .build();

        let uri = Atom::<types::Concept, types::atom::All, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/atoms");

        assert_concept_atoms_query(
            &uri,
            "",
            "",
            "",
            "false",
            "false",
            "30",
            "25",
            "some_api_key",
        );
        Ok(())
    }

    #[test]
    fn construct_concept_definition_uri_using_cui() -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;

        let uri = Definition::<types::Concept, _>::new(&config, cui).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/definitions");
        assert_eq!(uri.query(), Some("apiKey=some_api_key"));
        Ok(())
    }

    fn assert_concept_definition(
        url: &url::Url,
        sabs: &str,
        page_size: &str,
        page_number: &str,
        api_key: &str,
    ) {
        let mut query = url.query_pairs();
        assert_eq!(query.count(), 4);
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("sabs"), Cow::Borrowed(sabs)))
        );
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("pageSize"), Cow::Borrowed(page_size)))
        );
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("pageNumber"), Cow::Borrowed(page_number)))
        );
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("apiKey"), Cow::Borrowed(api_key)))
        );
    }

    #[test]
    fn construct_concept_definition_with_default_configuration_in_batches()
    -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let def_config = definition::Config::builder(cui).build();
        let batch = Batch::new(25.try_into()?, 1.try_into()?, def_config);

        let uri = Definition::<types::Concept, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/definitions");
        assert_concept_definition(&uri, "", "25", "1", "some_api_key");
        Ok(())
    }

    #[test]
    fn construct_concept_definition_with_single_sab_in_batches()
    -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let def_config = definition::Config::builder(cui)
            .try_add_source_vocabulary("SNOMEDCT_US")?
            .build();
        let batch = Batch::new(25.try_into()?, 1.try_into()?, def_config);

        let uri = Definition::<types::Concept, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/definitions");

        assert_concept_definition(&uri, "SNOMEDCT_US", "25", "1", "some_api_key");
        Ok(())
    }

    #[test]
    fn construct_concept_definition_with_multiple_sabs_in_batches()
    -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let def_config = definition::Config::builder(cui)
            .try_add_source_vocabulary("SNOMEDCT_US")?
            .try_add_source_vocabulary("MSH")?
            .build();
        let batch = Batch::new(25.try_into()?, 1.try_into()?, def_config);

        let uri = Definition::<types::Concept, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/definitions");
        assert_concept_definition(&uri, "SNOMEDCT_US,MSH", "25", "1", "some_api_key");
        Ok(())
    }

    #[test]
    fn construct_concept_definition_with_page_size() -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let def_config = definition::Config::builder(cui).build();
        let batch = Batch::new(200.try_into()?, 1.try_into()?, def_config);

        let uri = Definition::<types::Concept, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/definitions");
        assert_concept_definition(&uri, "", "200", "1", "some_api_key");
        Ok(())
    }

    #[test]
    fn construct_concept_definition_with_page_number() -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let def_config = definition::Config::builder(cui).build();
        let batch = Batch::new(25.try_into()?, 30.try_into()?, def_config);

        let uri = Definition::<types::Concept, _>::new(&config, &batch).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/definitions");
        assert_concept_definition(&uri, "", "25", "30", "some_api_key");
        Ok(())
    }

    #[test]
    fn construct_concept_definition_with_default_configuration()
    -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let def_config = definition::Config::builder(cui).build();

        let uri = Definition::<types::Concept, _>::new(&config, &def_config).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/definitions");
        assert_concept_definition(&uri, "", "25", "1", "some_api_key");
        Ok(())
    }

    #[test]
    fn construct_concept_definition_with_single_sab() -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let def_config = definition::Config::builder(cui)
            .try_add_source_vocabulary("SNOMEDCT_US")?
            .build();

        let uri = Definition::<types::Concept, _>::new(&config, &def_config).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/definitions");
        assert_concept_definition(&uri, "SNOMEDCT_US", "25", "1", "some_api_key");

        Ok(())
    }

    #[test]
    fn construct_concept_definition_with_multiple_sabs() -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let def_config = definition::Config::builder(cui)
            .try_add_source_vocabulary("SNOMEDCT_US")?
            .try_add_source_vocabulary("MSH")?
            .try_add_source_vocabulary("MTH")?
            .build();

        let uri = Definition::<types::Concept, _>::new(&config, &def_config).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/definitions");
        assert_concept_definition(&uri, "SNOMEDCT_US,MSH,MTH", "25", "1", "some_api_key");

        Ok(())
    }

    #[test]
    fn construct_concept_relation_uri_using_cui() -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;

        let uri = Relation::<types::Concept, _>::new(&config, cui).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/relations");
        assert_eq!(uri.query(), Some("apiKey=some_api_key"));
        Ok(())
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn construct_concept_relation_uri_with_default_configuration()
    -> Result<(), Box<dyn std::error::Error>> {
        let config = config::Config::builder("some_api_key").build()?;
        let cui: cui::Cui = "C0010200".parse()?;
        let relation_config = relation::config::Config::builder().target(cui).build()?;

        let uri = Relation::<types::Concept, _>::new(&config, &relation_config).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/relations");
        assert_eq!(
            uri.query(),
            Some(
                "includeRelationLabels=&includeAdditionalRelationLabels=&sabs=&includeObsolete=false&includeSuppressible=false&pageSize=25&pageNumber=1&apiKey=some_api_key"
            )
        );
        Ok(())
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn construct_concept_relation_url() -> Result<(), Box<dyn std::error::Error>> {
        let relation_config = [
            (
                relation::config::Config::builder()
                    .target("C0010200".parse()?)
                    .build()?,
                "includeRelationLabels=&includeAdditionalRelationLabels=&sabs=&includeObsolete=false&includeSuppressible=false&pageSize=25&pageNumber=1&apiKey=some_api_key",
            ),
            (
                relation::config::Config::builder()
                    .target("C0010200".parse()?)
                    .try_add_label("CHD")?
                    .build()?,
                "includeRelationLabels=CHD&includeAdditionalRelationLabels=&sabs=&includeObsolete=false&includeSuppressible=false&pageSize=25&pageNumber=1&apiKey=some_api_key",
            ),
            (
                relation::config::Config::builder()
                    .target("C0010200".parse()?)
                    .include_obsolete()
                    .build()?,
                "includeRelationLabels=&includeAdditionalRelationLabels=&sabs=&includeObsolete=true&includeSuppressible=false&pageSize=25&pageNumber=1&apiKey=some_api_key",
            ),
            (
                relation::config::Config::builder()
                    .target("C0010200".parse()?)
                    .include_suppressible()
                    .build()?,
                "includeRelationLabels=&includeAdditionalRelationLabels=&sabs=&includeObsolete=false&includeSuppressible=true&pageSize=25&pageNumber=1&apiKey=some_api_key",
            ),
            (
                relation::config::Config::builder()
                    .target("C0010200".parse()?)
                    .try_add_additional_label("isa")?
                    .build()?,
                "includeRelationLabels=&includeAdditionalRelationLabels=isa&sabs=&includeObsolete=false&includeSuppressible=false&pageSize=25&pageNumber=1&apiKey=some_api_key",
            ),
            (
                relation::config::Config::builder()
                    .target("C0010200".parse()?)
                    .try_add_source_vocabulary("Findings")?
                    .build()?,
                "includeRelationLabels=&includeAdditionalRelationLabels=&sabs=Findings&includeObsolete=false&includeSuppressible=false&pageSize=25&pageNumber=1&apiKey=some_api_key",
            ),
        ];

        for (config, query_params) in relation_config {
            let umls_config = config::Config::builder("some_api_key").build()?;

            let uri = Relation::<types::Concept, _>::new(&umls_config, &config).url();
            assert_eq!(uri.scheme(), "https");
            assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
            assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/relations");
            assert_eq!(uri.query(), Some(query_params));
        }

        let batch_relation_config = [
            (
                Batch::new(
                    25.try_into()?,
                    1.try_into()?,
                    relation::config::Config::builder()
                        .target("C0010200".parse()?)
                        .build()?,
                ),
                "includeRelationLabels=&includeAdditionalRelationLabels=&sabs=&includeObsolete=false&includeSuppressible=false&pageSize=25&pageNumber=1&apiKey=some_api_key",
            ),
            (
                Batch::new(
                    25.try_into()?,
                    1.try_into()?,
                    relation::config::Config::builder()
                        .target("C0010200".parse()?)
                        .try_add_label("CHD")?
                        .build()?,
                ),
                "includeRelationLabels=CHD&includeAdditionalRelationLabels=&sabs=&includeObsolete=false&includeSuppressible=false&pageSize=25&pageNumber=1&apiKey=some_api_key",
            ),
            (
                Batch::new(
                    25.try_into()?,
                    1.try_into()?,
                    relation::config::Config::builder()
                        .target("C0010200".parse()?)
                        .include_obsolete()
                        .build()?,
                ),
                "includeRelationLabels=&includeAdditionalRelationLabels=&sabs=&includeObsolete=true&includeSuppressible=false&pageSize=25&pageNumber=1&apiKey=some_api_key",
            ),
            (
                Batch::new(
                    25.try_into()?,
                    1.try_into()?,
                    relation::config::Config::builder()
                        .target("C0010200".parse()?)
                        .include_suppressible()
                        .build()?,
                ),
                "includeRelationLabels=&includeAdditionalRelationLabels=&sabs=&includeObsolete=false&includeSuppressible=true&pageSize=25&pageNumber=1&apiKey=some_api_key",
            ),
            (
                Batch::new(
                    25.try_into()?,
                    1.try_into()?,
                    relation::config::Config::builder()
                        .target("C0010200".parse()?)
                        .try_add_additional_label("isa")?
                        .build()?,
                ),
                "includeRelationLabels=&includeAdditionalRelationLabels=isa&sabs=&includeObsolete=false&includeSuppressible=false&pageSize=25&pageNumber=1&apiKey=some_api_key",
            ),
            (
                Batch::new(
                    25.try_into()?,
                    1.try_into()?,
                    relation::config::Config::builder()
                        .target("C0010200".parse()?)
                        .try_add_source_vocabulary("Findings")?
                        .build()?,
                ),
                "includeRelationLabels=&includeAdditionalRelationLabels=&sabs=Findings&includeObsolete=false&includeSuppressible=false&pageSize=25&pageNumber=1&apiKey=some_api_key",
            ),
            (
                Batch::new(
                    200.try_into()?,
                    1.try_into()?,
                    relation::config::Config::builder()
                        .target("C0010200".parse()?)
                        .build()?,
                ),
                "includeRelationLabels=&includeAdditionalRelationLabels=&sabs=&includeObsolete=false&includeSuppressible=false&pageSize=200&pageNumber=1&apiKey=some_api_key",
            ),
            (
                Batch::new(
                    25.try_into()?,
                    30.try_into()?,
                    relation::config::Config::builder()
                        .target("C0010200".parse()?)
                        .build()?,
                ),
                "includeRelationLabels=&includeAdditionalRelationLabels=&sabs=&includeObsolete=false&includeSuppressible=false&pageSize=25&pageNumber=30&apiKey=some_api_key",
            ),
        ];

        for (config, query_params) in batch_relation_config {
            let umls_config = config::Config::builder("some_api_key").build()?;

            let uri = Relation::<types::Concept, _>::new(&umls_config, &config).url();
            assert_eq!(uri.scheme(), "https");
            assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
            assert_eq!(uri.path(), "/rest/content/current/CUI/C0010200/relations");
            assert_eq!(uri.query(), Some(query_params));
        }

        Ok(())
    }

    #[test]
    fn construct_atom_parent_url() -> Result<(), Box<dyn std::error::Error>> {
        let umls_config = config::Config::builder("some_api_key").build()?;
        let aui: aui::Aui = "A8345234".parse()?;

        let uri = Parent::<types::Atom, _>::new(&umls_config, aui).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(uri.path(), "/rest/content/current/AUI/A8345234/parents");
        assert_eq!(
            uri.query(),
            Some("pageSize=25&pageNumber=1&apiKey=some_api_key")
        );

        let batch_parents = [
            (
                Batch::new(
                    300.try_into()?,
                    1.try_into()?,
                    "A8345234".parse::<aui::Aui>()?,
                ),
                "pageSize=300&pageNumber=1&apiKey=some_api_key",
            ),
            (
                Batch::new(
                    25.try_into()?,
                    30.try_into()?,
                    "A8345234".parse::<aui::Aui>()?,
                ),
                "pageSize=25&pageNumber=30&apiKey=some_api_key",
            ),
        ];

        for (config, query_params) in batch_parents {
            let uri = Parent::<types::Atom, _>::new(&umls_config, &config).url();
            assert_eq!(uri.scheme(), "https");
            assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
            assert_eq!(uri.path(), "/rest/content/current/AUI/A8345234/parents");
            assert_eq!(uri.query(), Some(query_params));
        }

        Ok(())
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn construct_source_concept_parent_url() -> Result<(), Box<dyn std::error::Error>> {
        let umls_config = config::Config::builder("some_api_key").build()?;
        let source_concept = SourceConcept::new("SNOMEDCT_US".try_into()?, "9468002".try_into()?);

        let uri = Parent::<types::Source, _>::new(&umls_config, source_concept).url();
        assert_eq!(uri.scheme(), "https");
        assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
        assert_eq!(
            uri.path(),
            "/rest/content/current/source/SNOMEDCT_US/9468002/parents"
        );
        assert_eq!(
            uri.query(),
            Some("pageSize=25&pageNumber=1&apiKey=some_api_key")
        );

        let sets = [
            (
                Batch::new(
                    300.try_into()?,
                    1.try_into()?,
                    SourceConcept::new("SNOMEDCT_US".try_into()?, "9468002".try_into()?),
                ),
                "pageSize=300&pageNumber=1&apiKey=some_api_key",
            ),
            (
                Batch::new(
                    25.try_into()?,
                    30.try_into()?,
                    SourceConcept::new("SNOMEDCT_US".try_into()?, "9468002".try_into()?),
                ),
                "pageSize=25&pageNumber=30&apiKey=some_api_key",
            ),
            (
                Batch::new(
                    300.try_into()?,
                    30.try_into()?,
                    SourceConcept::new("SNOMEDCT_US".try_into()?, "9468002".try_into()?),
                ),
                "pageSize=300&pageNumber=30&apiKey=some_api_key",
            ),
        ];

        for (batch, query) in sets {
            let uri = Parent::<types::Source, _>::new(&umls_config, &batch).url();
            assert_eq!(uri.scheme(), "https");
            assert_eq!(uri.host_str(), Some("uts-ws.nlm.nih.gov"));
            assert_eq!(
                uri.path(),
                "/rest/content/current/source/SNOMEDCT_US/9468002/parents"
            );
            assert_eq!(uri.query(), Some(query));
        }

        Ok(())
    }

    #[test]
    fn generate_source_asserted_concept_info_url() {
        let base_url = "http://localhost:8080/rest".parse().unwrap();
        let config = config::Config::builder("some_api_key")
            .base_url(base_url)
            .build()
            .expect("The non empty api key and valid base url withd default values should be able to build `Config` object.");

        let source_concept =
            SourceConcept::new("SNOMEDCT_US".parse().unwrap(), "9468002".parse().unwrap());

        let url = Info::<types::Source, _>::new(&config, &source_concept).url();
        assert_eq!(
            url.as_str(),
            "http://localhost:8080/rest/content/current/source/SNOMEDCT_US/9468002"
        );
    }

    #[cfg(feature = "reqwest")]
    #[test]
    fn generate_source_asserted_relations_url_using_configuration() {
        let base_url = "http://localhost:8080/rest".parse().unwrap();
        let config = config::Config::builder("some_api_key").base_url(base_url).build().expect("The non empty api key and valid base url withd default values should be able to build `Config` object.");

        let source_concept =
            SourceConcept::new("SNOMEDCT_US".parse().unwrap(), "9468002".parse().unwrap());

        let relation_config = relation::config::Config::builder()
            .target(source_concept)
            .build()
            .expect("Should be able to build configuration with default values");

        let url = Relation::<types::Source, _>::new(&config, &relation_config).url();
        assert_eq!(url.host_str(), Some("localhost"));
        assert_eq!(url.port(), Some(8080));
        assert_eq!(
            url.path(),
            "/rest/content/current/source/SNOMEDCT_US/9468002/relations"
        );

        let mut query = url.query_pairs();
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("includeRelationLabels"), Cow::Borrowed("")))
        );
        assert_eq!(
            query.next(),
            Some((
                Cow::Borrowed("includeAdditionalRelationLabels"),
                Cow::Borrowed("")
            ))
        );
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("includeObsolete"), Cow::Borrowed("false")))
        );
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("includeSuppressible"), Cow::Borrowed("false")))
        );
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("pageSize"), Cow::Borrowed("25")))
        );
        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("pageNumber"), Cow::Borrowed("1")))
        );

        assert_eq!(
            query.next(),
            Some((Cow::Borrowed("apiKey"), Cow::Borrowed("some_api_key")))
        );
    }

    #[test]
    fn generate_atom_children_url() {
        let value = "A10134087"
            .parse::<Aui>()
            .expect("Valid AUI format should parse to `Aui` object");

        let size = 25
            .try_into()
            .expect("Non-zero value should be converted to `NonZeroU64`");
        let number = 1
            .try_into()
            .expect("Non-zero value should be converted to `NonZeroU64`.");
        let batch = Batch::new(size, number, value);

        let base_url = "http://localhost:8080/rest".parse().unwrap();
        let config = config::Config::builder("some_api_key").base_url(base_url).build().expect("The non empty api key and valid base url withd default values should be able to build `Config` object.");

        let url = Children::new(&config, &batch).url();

        assert_eq!(url.path(), "/rest/content/current/AUI/A10134087/children");

        let mut pair = url.query_pairs();
        assert_eq!(
            pair.next(),
            Some((Cow::Borrowed("pageSize"), Cow::Borrowed("25")))
        );
        assert_eq!(
            pair.next(),
            Some((Cow::Borrowed("pageNumber"), Cow::Borrowed("1")))
        );
    }

    #[test]
    fn generate_atom_children_url_with_diferrent_umls_version() {
        let value = "A10134087"
            .parse::<Aui>()
            .expect("Valid AUI format should parse to `Aui` object");

        let size = 25
            .try_into()
            .expect("Non-zero value should be converted to `NonZeroU64`");
        let number = 1
            .try_into()
            .expect("Non-zero value should be converted to `NonZeroU64`.");
        let batch = Batch::new(size, number, value);

        let base_url = "http://localhost:8080/rest".parse().unwrap();
        let version = config::Version::Release {
            year: 2025,
            kind: config::ReleaseType::AA,
        };
        let config = config::Config::builder("some_api_key").version(version).base_url(base_url).build().expect("The non empty api key and valid base url withd default values should be able to build `Config` object.");

        let url = Children::new(&config, &batch).url();

        assert_eq!(url.path(), "/rest/content/2025AA/AUI/A10134087/children");

        let mut pair = url.query_pairs();
        assert_eq!(
            pair.next(),
            Some((Cow::Borrowed("pageSize"), Cow::Borrowed("25")))
        );
        assert_eq!(
            pair.next(),
            Some((Cow::Borrowed("pageNumber"), Cow::Borrowed("1")))
        );
    }

    #[test]
    fn generate_atom_children_url_with_max_page_size() {
        let value = "A10134087"
            .parse::<Aui>()
            .expect("Valid AUI format should parse to `Aui` object");

        let size = u64::MAX
            .try_into()
            .expect("Non-zero value should be converted to `NonZeroU64`");
        let number = 1
            .try_into()
            .expect("Non-zero value should be converted to `NonZeroU64`.");
        let batch = Batch::new(size, number, value);

        let base_url = "http://localhost:8080/rest".parse().unwrap();
        let config = config::Config::builder("some_api_key").base_url(base_url).build().expect("The non empty api key and valid base url withd default values should be able to build `Config` object.");

        let url = Children::new(&config, &batch).url();

        assert_eq!(url.path(), "/rest/content/current/AUI/A10134087/children");

        let mut pair = url.query_pairs();
        assert_eq!(
            pair.next(),
            Some((
                Cow::Borrowed("pageSize"),
                Cow::Borrowed("18446744073709551615")
            ))
        );
        assert_eq!(
            pair.next(),
            Some((Cow::Borrowed("pageNumber"), Cow::Borrowed("1")))
        );
    }

    #[test]
    fn generate_atom_children_with_max_page_number() {
        let value = "A10134087"
            .parse::<Aui>()
            .expect("Valid AUI format should parse to `Aui` object");

        let size = 25
            .try_into()
            .expect("Non-zero value should be converted to `NonZeroU64`");
        let number = u64::MAX
            .try_into()
            .expect("Non-zero value should be converted to `NonZeroU64`.");
        let batch = Batch::new(size, number, value);

        let base_url = "http://localhost:8080/rest".parse().unwrap();
        let config = config::Config::builder("some_api_key").base_url(base_url).build().expect("The non empty api key and valid base url withd default values should be able to build `Config` object.");

        let url = Children::new(&config, &batch).url();

        assert_eq!(url.path(), "/rest/content/current/AUI/A10134087/children");

        let mut pair = url.query_pairs();
        assert_eq!(
            pair.next(),
            Some((Cow::Borrowed("pageSize"), Cow::Borrowed("25")))
        );
        assert_eq!(
            pair.next(),
            Some((
                Cow::Borrowed("pageNumber"),
                Cow::Borrowed("18446744073709551615")
            ))
        );
    }

    #[test]
    fn generate_source_asserted_url_using_source_concept() {
        let source = "SNOMEDCT_US"
            .parse()
            .expect("Non-empty string should be parsed to DisplayName");
        let code = "9468002"
            .parse()
            .expect("Non-empty string should be parsed to DisplayName");
        let source_concept = SourceConcept::new(source, code);

        let base_url = "http://localhost:8080/rest".parse().unwrap();
        let config = config::Config::builder("some_api_key").base_url(base_url).build().expect("The non empty api key and valid base url withd default values should be able to build `Config` object.");

        let url = Children::<types::Source, _>::new(&config, &source_concept).url();
        assert_eq!(
            url.path(),
            "/rest/content/current/source/SNOMEDCT_US/9468002/children"
        );

        let mut pair = url.query_pairs();
        assert_eq!(
            pair.next(),
            Some((Cow::Borrowed("pageSize"), Cow::Borrowed("25")))
        );
        assert_eq!(
            pair.next(),
            Some((Cow::Borrowed("pageNumber"), Cow::Borrowed("1")))
        );
    }

    #[test]
    fn generate_source_asserted_url_using_batch_source_concept() {
        let source = "SNOMEDCT_US"
            .parse()
            .expect("Non-empty string should be parsed to DisplayName");
        let code = "9468002"
            .parse()
            .expect("Non-empty string should be parsed to DisplayName");
        let source_concept = SourceConcept::new(source, code);
        let size = 10
            .try_into()
            .expect("Non-zero value should be converted to NonZeroU64");
        let number = 80
            .try_into()
            .expect("Non-zero value should be converted to NonZeroU64");
        let batch = Batch::new(size, number, source_concept);

        let base_url = "http://localhost:8080/rest".parse().unwrap();
        let config = config::Config::builder("some_api_key").base_url(base_url).build().expect("The non empty api key and valid base url withd default values should be able to build `Config` object.");

        let url = Children::<types::Source, _>::new(&config, &batch).url();
        assert_eq!(
            url.path(),
            "/rest/content/current/source/SNOMEDCT_US/9468002/children"
        );

        let mut pair = url.query_pairs();
        assert_eq!(
            pair.next(),
            Some((Cow::Borrowed("pageSize"), Cow::Borrowed("10")))
        );
        assert_eq!(
            pair.next(),
            Some((Cow::Borrowed("pageNumber"), Cow::Borrowed("80")))
        );
    }
}
