use crate::dto::serde::{bool_as_string, umls_url_string_to_ancestor};
use crate::types;
use crate::{ancestor::Ancestor, dto::display_name::DisplayName};
use serde::{Deserialize, Serialize};
use umls_http::WithoutClient;
use url::Url;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
/// A summary of one source-specific atom associated with a UMLS concept.
pub struct AtomResponse {
    /// The Atom Unique Identifier (AUI).
    pub ui: DisplayName,

    /// Whether the atom is suppressible.
    #[serde(with = "bool_as_string")]
    pub suppressible: bool,

    /// Whether the atom is obsolete.
    #[serde(with = "bool_as_string")]
    pub obsolete: bool,
    /// The abbreviation of the atom's root source vocabulary.
    pub root_source: DisplayName,
    /// The source vocabulary's term-type abbreviation.
    pub term_type: DisplayName,
    /// The atom's language code.
    pub language: DisplayName,
    /// The human-readable atom name.
    pub name: DisplayName,
    /// The respecitve ancestors client.
    #[serde(with = "umls_url_string_to_ancestor", default)]
    pub ancestors: Option<Ancestor<WithoutClient, types::Atom, Url>>,
}

#[cfg(test)]
mod test {

    use serde_json::json;

    use super::*;

    #[test]
    fn serialize_atom_response_with_none_ancestors() {
        let object = AtomResponse {
            ui: "A8345234"
                .parse()
                .expect("The non-empty string should be conver to DisplayName"),
            suppressible: false,
            obsolete: false,
            root_source: "ICD8CM"
                .parse()
                .expect("The non-empty string should be conver to DisplayName"),
            term_type: "PT"
                .parse()
                .expect("The non-empty string should be conver to DisplayName"),
            language: "ENG"
                .parse()
                .expect("The non-empty string should be conver to DisplayName"),
            name: "Benign paroxysmal positional vertigo"
                .parse()
                .expect("The non-empty string should be conver to DisplayName"),
            ancestors: None,
        };
        let json_value = serde_json::to_value(&object)
            .expect("The value serializable object should be serialize to JSON value.");
        assert_eq!(json_value["ui"], "A8345234");
        assert_eq!(json_value["suppressible"], "false");
        assert_eq!(json_value["obsolete"], "false");
        assert_eq!(json_value["rootSource"], "ICD8CM");
        assert_eq!(json_value["termType"], "PT");
        assert_eq!(json_value["language"], "ENG");
        assert_eq!(json_value["name"], "Benign paroxysmal positional vertigo");
        assert_eq!(json_value["ancestors"], "NONE");
    }

    #[test]
    fn serialize_atom_response_with_non_none_ancestors() {
        let url = "https://uts-ws.nlm.nih.gov/rest/content/2016AA/AUI/A10133773/ancestors"
            .parse::<Url>()
            .expect("The valid URL string should be parsed to Url object");
        let ancestors = Ancestor::<_, types::Atom, _>::new(url);

        let object = AtomResponse {
            ui: "A8345234"
                .parse()
                .expect("The non-empty string should be parsed to DisplayName"),
            suppressible: false,
            obsolete: false,
            root_source: "ICD8CM"
                .parse()
                .expect("The non-empty string should be parsed to DisplayName"),
            term_type: "PT"
                .parse()
                .expect("The non-empty string should be parsed to DisplayName"),
            language: "ENG"
                .parse()
                .expect("The non-empty string should be parsed to DisplayName"),
            name: "Benign paroxysmal positional vertigo"
                .parse()
                .expect("The non-empty string should be parsed to DisplayName"),
            ancestors: Some(ancestors),
        };

        let json_value = serde_json::to_value(&object)
            .expect("The valid JSON should be serialize to JSON value.");
        assert_eq!(json_value["ui"], "A8345234");
        assert_eq!(json_value["suppressible"], "false");
        assert_eq!(json_value["obsolete"], "false");
        assert_eq!(json_value["rootSource"], "ICD8CM");
        assert_eq!(json_value["termType"], "PT");
        assert_eq!(json_value["language"], "ENG");
        assert_eq!(json_value["name"], "Benign paroxysmal positional vertigo");
        assert_eq!(
            json_value["ancestors"],
            "https://uts-ws.nlm.nih.gov/rest/content/2016AA/AUI/A10133773/ancestors"
        );
    }

    #[test]
    fn deserialize_json_with_none_ancestors_to_atom_response() {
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
        let object = serde_json::from_value::<AtomResponse>(json_value)
            .expect("The JSON value should be deseralize to `AtomResponse`.");
        assert_eq!(object.ui.as_str(), "A8345234");
        assert!(!object.suppressible);
        assert!(!object.obsolete);
        assert_eq!(object.root_source.as_str(), "ICD9CM");
        assert_eq!(object.term_type.as_str(), "PT");
        assert_eq!(object.language.as_str(), "ENG");
        assert_eq!(object.name.as_str(), "Benign paroxysmal positional vertigo");
        assert!(object.ancestors.is_none());
    }

    #[test]
    fn deserialize_json_with_ancestors_to_atom_response() {
        let json_value = json!({
            "classType" : "Atom",
            "ui" : "A10133773",
            "suppressible" : "false",
            "obsolete" : "false",
            "rootSource" : "HL7V3.0",
            "termType" : "PT",
            "code" : "https://uts-ws.nlm.nih.gov/rest/content/2016AA/source/HL7V3.0/_IntrabursalRoute",
            "concept" : "https://uts-ws.nlm.nih.gov/rest/content/2016AA/CUI/C1522205",
            "sourceConcept" : "https://uts-ws.nlm.nih.gov/rest/content/2016AA/source/HL7V3.0/21172",
            "sourceDescriptor" : "NONE",
            "attributes" : "https://uts-ws.nlm.nih.gov/rest/content/2016AA/AUI/A10133773/attributes",
            "parents" : "https://uts-ws.nlm.nih.gov/rest/content/2016AA/AUI/A10133773/parents",
            "ancestors" : "https://uts-ws.nlm.nih.gov/rest/content/2016AA/AUI/A10133773/ancestors",
            "children" : "https://uts-ws.nlm.nih.gov/rest/content/2016AA/AUI/A10133773/children",
            "descendants" : "https://uts-ws.nlm.nih.gov/rest/content/2016AA/AUI/A10133773/descendants",
            "relations" : "https://uts-ws.nlm.nih.gov/rest/content/2016AA/AUI/A10133773/relations",
            "name" : "IntrabursalRoute",
            "language" : "ENG"
        });
        let object = serde_json::from_value::<AtomResponse>(json_value)
            .expect("The JSON value should be deserialized to `AtomResponse`.");
        assert_eq!(object.ui.as_str(), "A10133773");
        assert!(!object.suppressible);
        assert!(!object.obsolete);
        assert_eq!(object.root_source.as_str(), "HL7V3.0");
        assert_eq!(object.term_type.as_str(), "PT");
        assert_eq!(object.language.as_str(), "ENG");
        assert_eq!(object.name.as_str(), "IntrabursalRoute");
    }
}
