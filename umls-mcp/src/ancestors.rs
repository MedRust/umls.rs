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
            .await?;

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
            .await?;

        Ok(body)
    }
}

/// Represents source-asserted concept ancestors dto.
pub mod source_ancestors {

    use umls_client::dto::{atom::AtomResponse, source::SourceAtomCluster};

    /// Represents response body of the ancestors.
    #[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
    #[serde(tag = "classType")]
    #[non_exhaustive]
    pub enum Payload {
        /// Represents atom class type object.
        Atom(AtomResponse),

        /// Represents source class type object.
        #[serde(rename = "SourceAtomCluster")]
        Source(SourceAtomCluster),
    }

    impl Payload {
        /// Returns atom object if present.
        pub fn atom(self) -> Option<AtomResponse> {
            match self {
                Self::Atom(value) => Some(value),
                _ => None,
            }
        }

        /// Returns source atom cluster if present.
        pub fn source_atom_cluster(self) -> Option<SourceAtomCluster> {
            match self {
                Self::Source(value) => Some(value),
                _ => None,
            }
        }
    }

    #[cfg(test)]
    mod test {
        use super::*;
        use serde_json::json;
        use umls_client::{children::Children, relation::Relation, types};

        #[test]
        fn deserialize_atom_json_to_payload() {
            let json_value = json!({
                "classType": "Atom",
                "ui": "A8345234",
                "sourceDescriptor": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/ICD9CM/386.11",
                "sourceConcept": "NONE",
                "concept": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/CUI/C0155502",
                "suppressible": "false",
                "obsolete": "false",
                "rootSource": "ICD9CM",
                "termType": "PT",
                "code": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/ICD9CM/386.11",
                "language": "ENG",
                "name": "Benign paroxysmal positional vertigo",
                "ancestors": "NONE",
                "descendants": "NONE",
                "attributes": "NONE",
                "relations": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/AUI/A8345234/relations",
                "children": "NONE",
                "parents": "NONE"
            });
            let object = serde_json::from_value::<Payload>(json_value)
                .expect("The value atom class type JSON value should be serialize to payload")
                .atom()
                .expect("The JSON object class type is atom should deserialize to atom");
            assert_eq!(object.ui.as_str(), "A8345234");
            assert!(!object.suppressible);
            assert!(!object.obsolete);
            assert_eq!(object.root_source.as_str(), "ICD9CM");
            assert_eq!(object.language.as_str(), "ENG");
            assert_eq!(object.name.as_str(), "Benign paroxysmal positional vertigo");
            assert_eq!(object.term_type.as_str(), "PT");
        }

        #[test]
        fn deserialize_source_atom_cluster_json_payload() {
            let json_value = json!({
                "classType": "SourceAtomCluster",
                "ui": "9468002",
                "suppressible": false,
                "obsolete": false,
                "rootSource": "SNOMEDCT_US",
                "atomCount": 8,
                "cVMemberCount": 0,
                "attributes": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/attributes",
                "atoms": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/atoms",
                "ancestors": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/ancestors",
                "parents": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/parents",
                "children": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/children",
                "descendants": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/descendants",
                "relations": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/relations",
                "definitions": "NONE",
                "concepts": "https://uts-ws.nlm.nih.gov/rest/search/2026AB?string=9468002&sabs=SNOMEDCT_US&searchType=exact&inputType=sourceUi",
                "defaultPreferredAtom": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/atoms/preferred",
                "name": "Closed fracture of carpal bone"
            });
            let object = serde_json::from_value::<Payload>(json_value)
                .expect("The valid json object should be deserialize to payload")
                .source_atom_cluster()
                .expect("The source atom cluster class type should be deserialize object.");
            assert_eq!(object.ui().as_str(), "9468002");
            assert!(!object.suppressible());
            assert!(!object.obsolete());
            assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
            assert_eq!(object.atom_count(), 8);
            assert_eq!(object.cv_member_count(), 0);
            assert_eq!(object.name().as_str(), "Closed fracture of carpal bone");
            assert_eq!(
                object.relations().as_ref().map(|x| x.value().as_str()),
                Some(
                    "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/relations"
                )
            );
            assert_eq!(
                object.children().as_ref().map(|x| x.value().as_str()),
                Some(
                    "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/children"
                )
            );
        }

        #[test]
        fn serialize_atom_payload() {
            let response = AtomResponse {
                ui: "A8345234".parse().unwrap(),
                suppressible: false,
                obsolete: false,
                root_source: "ICD9CM".parse().unwrap(),
                term_type: "PT".parse().unwrap(),
                language: "ENG".parse().unwrap(),
                name: "Benign paroxysmal positional vertigo".parse().unwrap(),
            };
            let payload = Payload::Atom(response);
            let json_value = serde_json::to_value(&payload)
                .expect("The valid payload should be serialize into JSON value.");
            assert!(json_value.is_object());
            assert_eq!(json_value["ui"], "A8345234");
            assert_eq!(json_value["suppressible"], "false");
            assert_eq!(json_value["obsolete"], "false");
            assert_eq!(json_value["termType"], "PT");
            assert_eq!(json_value["language"], "ENG");
            assert_eq!(json_value["name"], "Benign paroxysmal positional vertigo");
        }

        #[test]
        fn serialize_source_atom_cluster_payload() {
            let url = "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/relations".parse().unwrap();
            let relation = Relation::<_, types::Source, _>::new(url);

            let url = "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/children".parse().unwrap();
            let children = Children::<_, types::Source, _>::new(url);
            let response = SourceAtomCluster::new(
                "9468002".parse().unwrap(),
                "Closed fracture of carpal bone".parse().unwrap(),
                "SNOMEDCT_US".parse().unwrap(),
                false,
                false,
                8,
                0,
                Some(relation),
                Some(children),
            );
            let payload = Payload::Source(response);
            let json_value = serde_json::to_value(&payload)
                .expect("The valid payload should be serialize to JSON value");
            assert!(json_value.is_object());
            assert_eq!(json_value["ui"], "9468002");
            assert_eq!(json_value["name"], "Closed fracture of carpal bone");
            assert_eq!(json_value["suppressible"], false);
            assert_eq!(json_value["obsolete"], false);
            assert_eq!(json_value["atomCount"], 8);
            assert_eq!(json_value["cVMemberCount"], 0);
            assert_eq!(
                json_value["relations"],
                "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/relations"
            );
            assert_eq!(
                json_value["children"],
                "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/children"
            );
        }
    }
}
