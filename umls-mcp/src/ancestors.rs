//! Encapsulates the fetch UMLS ancestors.
//!
//! The module allows fetching UMLS atom ancestors and source-asserted concept ancestors.
use std::marker::PhantomData;

use umls_client::{
    config,
    core::aui::Aui,
    dto::{atom::AtomResponse, batch::Batch, source::SourceConcept},
    types,
};
use umls_http::{WithoutClient, reqwest::Client};
use umls_util::{Content, Page};

/// Encapsulates the url builder.
pub mod url {
    use std::marker::PhantomData;

    use umls_client::{
        config::Config,
        core::aui::Aui,
        dto::{batch::Batch, source::SourceConcept},
        search::core::{DEFAULT_PAGE_NUMBER, DEFAULT_PAGE_SIZE},
        types,
    };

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
}

/// Represents UMLS ancestors client.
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

impl Ancestor<Client, types::Atom, Aui> {
    /// Fetches atom ancestors for given given [`Aui`].
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Page<Content<AtomResponse>>, Box<dyn std::error::Error>> {
        let url = url::Ancestor::new(self.value(), umls_config).url();
        let url = umls_config.authenticated_url(url);

        let body = self
            .client()
            .fetch_page_content::<_, AtomResponse>(url)
            .await?;

        Ok(body)
    }
}

impl Ancestor<Client, types::Atom, Batch<Aui>> {
    /// Fetches UMLS atom ancestors for given batch atom.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Page<Content<AtomResponse>>, Box<dyn std::error::Error>> {
        let url = url::Ancestor::new(self.value(), umls_config).url();
        let url = umls_config.authenticated_url(url);

        let body = self
            .client()
            .fetch_page_content::<_, AtomResponse>(url)
            .await?;

        Ok(body)
    }
}

impl Ancestor<Client, types::Source, SourceConcept> {
    /// Fetches UMLS source-asserted concept ancestors.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Page<Content<source_ancestors::Payload>>, Box<dyn std::error::Error>> {
        let url = url::Ancestor::new(self.value(), umls_config).url();
        let url = umls_config.authenticated_url(url);

        let body = self
            .client()
            .fetch_page_content::<_, source_ancestors::Payload>(url)
            .await
            .inspect_err(|x| log::error!("HTTP fetched with error: {:#?}", x))?;

        Ok(body)
    }
}

impl Ancestor<Client, types::Source, Batch<SourceConcept>> {
    /// Fetches UMLS source-asserted concept ancestors.
    pub async fn fetch(
        self,
        umls_config: &config::Config,
    ) -> Result<Page<Content<source_ancestors::Payload>>, Box<dyn std::error::Error>> {
        let url = url::Ancestor::new(self.value(), umls_config).url();
        let url = umls_config.authenticated_url(url);

        let body = self
            .client()
            .fetch_page_content::<_, source_ancestors::Payload>(url)
            .await
            .inspect_err(|e| log::error!("Failed with error: {:?}", e))?;

        Ok(body)
    }
}

/// Represents source-asserted concept ancestors dto.
pub mod source_ancestors {

    use umls_client::{
        children::Children,
        dto::{
            atom::AtomResponse, display_name::DisplayName, relation::ClassType,
            serde::optional_url, source::SourceAtomCluster,
        },
        relation::Relation,
    };
    use url::Url;

    /// Represents [`Payload`] conversion erros.
    #[derive(Debug, thiserror::Error, PartialEq, Eq)]
    #[non_exhaustive]
    pub enum Error {
        /// Not a source atom cluster
        #[error("Not a source atom cluster class type")]
        NotASourceAtomCluster,

        /// Not an atom.
        #[error("Not a atom class type")]
        NotAnAtom,

        /// Represents missing term type.
        #[error("Missing term type")]
        MissingTermType,

        /// Represents missing language.
        #[error("Missing language")]
        MissingLanguage,

        /// Represents missing atom count
        #[error("Missing atom count")]
        MissingAtomCount,

        /// Represents missing content-view member count
        #[error("Missing content value member count")]
        MissingCVMemberCount,

        /// Represents missing relations
        #[error("Missing relation")]
        MissingRelation,
    }

    /// Represents Serializable payload for payload
    #[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
    #[serde(rename_all = "camelCase")]
    pub struct Payload {
        class_type: ClassType,
        ui: DisplayName,
        suppressible: bool,
        obsolete: bool,
        root_source: DisplayName,
        atom_count: Option<u64>,
        cv_member_count: Option<u64>,
        term_type: Option<DisplayName>,
        language: Option<DisplayName>,
        #[serde(with = "optional_url")]
        attributes: Option<Url>,
        #[serde(with = "optional_url")]
        atoms: Option<Url>,
        #[serde(with = "optional_url")]
        ancestors: Option<Url>,
        #[serde(with = "optional_url")]
        parents: Option<Url>,
        #[serde(with = "optional_url")]
        children: Option<Url>,
        #[serde(with = "optional_url")]
        descendants: Option<Url>,
        #[serde(with = "optional_url")]
        relations: Option<Url>,
        #[serde(with = "optional_url")]
        definitions: Option<Url>,
        #[serde(with = "optional_url")]
        concepts: Option<Url>,
        #[serde(with = "optional_url")]
        default_preferred_atom: Option<Url>,
        name: DisplayName,
    }

    impl Payload {
        /// Returns class type.
        pub fn class_type(&self) -> ClassType {
            self.class_type
        }

        /// Returns true iff respective object is atom class type.
        pub fn is_atom_class_type(&self) -> bool {
            self.class_type == ClassType::Atom
        }

        /// Returns true iff the respective object is source atom cluster object.
        pub fn is_source_atom_cluster_class_type(&self) -> bool {
            self.class_type == ClassType::SourceAtomCluster
        }

        /// Convert to [`AtomResponse`] object.
        ///
        /// # Errors
        /// - [`Error::NotAnAtom`]: When object class type is not `Atom`.
        /// - [`Error::MissingTermType`]: When missing term type.
        /// - [`Error::MissingLanguage`]: When missing language.
        pub fn try_into_atom(self) -> Result<AtomResponse, Error> {
            self.try_into()
        }

        /// Convert to [`SourceAtomCluster`] object.
        ///
        /// # Errors
        /// - [`Error::NotASourceAtomCluster`]: When object class type is not `SourceAtomCluster`.
        /// - [`Error::MissingAtomCount`]: When missing atom count.
        /// - [`Error::MissingCVMemberCount`]: When missing content-view member count.
        pub fn try_into_source_atom_cluster(self) -> Result<SourceAtomCluster, Error> {
            self.try_into()
        }
    }

    impl TryFrom<Payload> for SourceAtomCluster {
        type Error = Error;

        fn try_from(value: Payload) -> Result<Self, Self::Error> {
            if !value.is_source_atom_cluster_class_type() {
                return Err(Error::NotASourceAtomCluster);
            }

            let relation = value.relations.map(Relation::new);
            let children = value.children.map(Children::new);

            Ok(SourceAtomCluster::new(
                value.ui,
                value.name,
                value.root_source,
                value.suppressible,
                value.obsolete,
                value.atom_count.ok_or(Error::MissingAtomCount)?,
                value.cv_member_count.ok_or(Error::MissingCVMemberCount)?,
                relation,
                children,
            ))
        }
    }

    impl TryFrom<Payload> for AtomResponse {
        type Error = Error;

        fn try_from(value: Payload) -> Result<Self, Self::Error> {
            if !value.is_atom_class_type() {
                return Err(Error::NotAnAtom);
            }

            Ok(AtomResponse {
                ui: value.ui,
                suppressible: value.suppressible,
                obsolete: value.obsolete,
                root_source: value.root_source,
                term_type: value.term_type.ok_or(Error::MissingTermType)?,
                language: value.language.ok_or(Error::MissingLanguage)?,
                name: value.name,
            })
        }
    }
}
