//! A DTO object for ancestors. The source-asserted concept ancestors object can be of two class
//! types:
//! - Atom
//! - SourceAtomCluster
//!
//! The [`Payload`] enumaration with use of `serde` crate's tag feature to map based on `classType`.
use crate::dto::{atom::AtomResponse, source::SourceAtomCluster};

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
    use crate::{ancestor::Ancestor, children::Children, relation::Relation, types};
    use serde_json::json;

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
            ancestors: None,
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
        let url =
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/relations"
                .parse()
                .unwrap();
        let relation = Relation::<_, types::Source, _>::new(url);

        let url =
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/children"
                .parse()
                .unwrap();
        let children = Children::<_, types::Source, _>::new(url);

        let url = "https://uts-ws.nlm.nih.gov/rest/content/2016AA/source/SNOMEDCT_US/10934241000119100/ancestors".parse().unwrap();
        let ancestors = Ancestor::new(url);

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
            Some(ancestors),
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
