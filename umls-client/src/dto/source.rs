use crate::{
    ancestor, children,
    dto::serde::{
        umls_string_url_to_children, umls_string_url_to_relation, umls_url_string_to_ancestor,
    },
};
use serde::{Deserialize, Serialize};
use umls_http::WithoutClient;

#[cfg(feature = "schemars")]
use schemars::JsonSchema;

use crate::{dto::display_name::DisplayName, relation, types};

/// A source-asserted concept or atom cluster defined by a source vocabulary (such as SNOMED CT or MeSH).
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceAtomCluster {
    ui: DisplayName,
    /// Human-readable name.
    name: DisplayName,
    root_source: DisplayName,
    suppressible: bool,
    obsolete: bool,
    atom_count: u64,
    #[serde(rename = "cVMemberCount")]
    cv_member_count: u64,

    #[serde(with = "umls_string_url_to_relation", default)]
    relations: Option<relation::Relation<WithoutClient, types::Source, url::Url>>,

    #[serde(with = "umls_string_url_to_children", default)]
    children: Option<children::Children<WithoutClient, types::Source, url::Url>>,

    #[serde(with = "umls_url_string_to_ancestor")]
    ancestors: Option<ancestor::Ancestor<WithoutClient, types::Source, url::Url>>,
}

impl SourceAtomCluster {
    /// Creates a new [`SourceAtomCluster`].
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        ui: DisplayName,
        name: DisplayName,
        root_source: DisplayName,
        suppressible: bool,
        obsolete: bool,
        atom_count: u64,
        cv_member_count: u64,
        relations: Option<relation::Relation<WithoutClient, types::Source, url::Url>>,
        children: Option<children::Children<WithoutClient, types::Source, url::Url>>,
        ancestors: Option<ancestor::Ancestor<WithoutClient, types::Source, url::Url>>,
    ) -> Self {
        Self {
            ui,
            name,
            root_source,
            suppressible,
            obsolete,
            atom_count,
            cv_member_count,
            relations,
            children,
            ancestors,
        }
    }

    /// Returns the unique identifier (e.g. SNOMED CT code) of this source concept.
    pub fn ui(&self) -> &DisplayName {
        &self.ui
    }

    /// Returns the human-readable preferred name of this source concept.
    pub fn name(&self) -> &DisplayName {
        &self.name
    }

    /// Returns a root source vocabulary abbreviation (e.g. SNOMEDCT_US).
    pub fn root_source(&self) -> &DisplayName {
        &self.root_source
    }

    /// Returns `true` if the source concept is marked as suppressible.
    pub fn suppressible(&self) -> bool {
        self.suppressible
    }

    /// Returns `true` if the source concept is obsolete.
    pub fn obsolete(&self) -> bool {
        self.obsolete
    }

    /// Returns number of atoms associated with this source concept.
    pub fn atom_count(&self) -> u64 {
        self.atom_count
    }

    /// Returns the number of Content View (CV) memberships for this source concept.
    pub fn cv_member_count(&self) -> u64 {
        self.cv_member_count
    }

    /// Returns relations client.
    pub fn relations(&self) -> Option<&relation::Relation<WithoutClient, types::Source, url::Url>> {
        self.relations.as_ref()
    }

    /// Returns children client.
    pub fn children(&self) -> Option<&children::Children<WithoutClient, types::Source, url::Url>> {
        self.children.as_ref()
    }

    /// Returns ancestors client.
    pub fn ancestors(&self) -> Option<&ancestor::Ancestor<WithoutClient, types::Source, url::Url>> {
        self.ancestors.as_ref()
    }
}

/// A source-asserted concept identified by its source vocabulary and code.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(JsonSchema))]
pub struct SourceConcept {
    source: DisplayName,
    code: DisplayName,
}

impl SourceConcept {
    /// Creates a new [`SourceConcept`] with the given source vocabulary and code.
    pub fn new(source: DisplayName, code: DisplayName) -> Self {
        Self { source, code }
    }

    /// Returns the root source vocabulary abbreviation (e.g. SNOMEDCT_US).
    pub fn source(&self) -> &DisplayName {
        &self.source
    }

    /// Returns the unique code/identifier of associated source vocabulary.
    pub fn code(&self) -> &DisplayName {
        &self.code
    }
}

#[cfg(test)]
mod test {

    use serde_json::json;

    use crate::{ancestor::Ancestor, children::Children, relation::Relation};

    use super::*;

    #[test]
    fn serialize_source_concept_infomation() {
        let relation_url: url::Url =
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/relations"
                .parse()
                .unwrap();
        let relations = Relation::<_, types::Source, _>::new(relation_url);

        let children_url: url::Url =
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/children"
                .parse()
                .unwrap();
        let children = Children::<_, types::Source, _>::new(children_url);

        let ancestors_url = "https://uts-ws.nlm.nih.gov/rest/content/2016AA/source/SNOMEDCT_US/10934241000119100/ancestors".parse().unwrap();
        let ancestors = Ancestor::new(ancestors_url);

        let object = SourceAtomCluster::new(
            "9468002".try_into().unwrap(),
            "Closed fracture of carpal bone".try_into().unwrap(),
            "SNOMEDCT_US".try_into().unwrap(),
            false,
            false,
            8,
            0,
            Some(relations),
            Some(children),
            Some(ancestors),
        );

        let value = serde_json::to_value(object).unwrap();
        assert_eq!(value["ui"], "9468002");
        assert_eq!(value["suppressible"], false);
        assert_eq!(value["obsolete"], false);
        assert_eq!(value["rootSource"], "SNOMEDCT_US");
        assert_eq!(value["atomCount"], 8);
        assert_eq!(value["cVMemberCount"], 0);
        assert_eq!(value["name"], "Closed fracture of carpal bone");
        assert_eq!(
            value["relations"],
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/relations"
        );
        assert_eq!(
            value["children"],
            "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/children"
        );
        assert_eq!(
            value["ancestors"],
            "https://uts-ws.nlm.nih.gov/rest/content/2016AA/source/SNOMEDCT_US/10934241000119100/ancestors"
        );
    }

    #[test]
    fn serialize_source_atom_cluster_with_no_relations() {
        let object = SourceAtomCluster::new(
            "9468002".try_into().unwrap(),
            "Closed fracture of carpal bone".try_into().unwrap(),
            "SNOMEDCT_US".try_into().unwrap(),
            false,
            false,
            8,
            0,
            None,
            None,
            None,
        );

        let value = serde_json::to_value(object).unwrap();
        assert_eq!(value["ui"], "9468002");
        assert_eq!(value["suppressible"], false);
        assert_eq!(value["obsolete"], false);
        assert_eq!(value["rootSource"], "SNOMEDCT_US");
        assert_eq!(value["atomCount"], 8);
        assert_eq!(value["cVMemberCount"], 0);
        assert_eq!(value["name"], "Closed fracture of carpal bone");
        assert_eq!(value["relations"], "NONE");
        assert_eq!(value["children"], "NONE");
        assert_eq!(value["ancestors"], "NONE");
    }

    #[test]
    fn deserialize_json_to_source_atom_cluster() {
        let json_value = json!({
            "ui": "9468002",
            "suppressible": false,
            "obsolete": false,
            "rootSource": "SNOMEDCT_US",
            "atomCount": 8,
            "cVMemberCount": 0,
            "relations": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/relations",
            "children": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/children",
            "ancestors": "https://uts-ws.nlm.nih.gov/rest/content/2016AA/source/SNOMEDCT_US/10934241000119100/ancestors",
            "name": "Closed fracture of carpal bone"
        });

        let object = serde_json::from_value::<SourceAtomCluster>(json_value).unwrap();
        assert_eq!(object.ui().as_str(), "9468002");
        assert!(!object.suppressible());
        assert!(!object.obsolete());
        assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
        assert_eq!(object.atom_count(), 8);
        assert_eq!(object.cv_member_count(), 0);
        assert_eq!(object.name().as_str(), "Closed fracture of carpal bone");
        assert_eq!(
            object.relations().map(|x| x.value().as_str()),
            Some(
                "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/relations"
            )
        );
        assert_eq!(
            object.children().map(|x| x.value().as_str()),
            Some(
                "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/children"
            )
        );
        assert_eq!(
            object.ancestors().map(|x| x.value().as_str()),
            Some(
                "https://uts-ws.nlm.nih.gov/rest/content/2016AA/source/SNOMEDCT_US/10934241000119100/ancestors"
            )
        );
    }

    #[test]
    fn deserialize_json_to_source_atom_cluster_without_relations() {
        let json_value = json!({
            "ui": "9468002",
            "suppressible": false,
            "obsolete": false,
            "rootSource": "SNOMEDCT_US",
            "atomCount": 8,
            "cVMemberCount": 0,
            "relations": "NONE",
            "children": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/children",
            "ancestors": "https://uts-ws.nlm.nih.gov/rest/content/2016AA/source/SNOMEDCT_US/10934241000119100/ancestors",
            "name": "Closed fracture of carpal bone"
        });

        let object = serde_json::from_value::<SourceAtomCluster>(json_value).unwrap();
        assert_eq!(object.ui().as_str(), "9468002");
        assert!(!object.suppressible());
        assert!(!object.obsolete());
        assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
        assert_eq!(object.atom_count(), 8);
        assert_eq!(object.cv_member_count(), 0);
        assert_eq!(object.name().as_str(), "Closed fracture of carpal bone");
        assert!(object.relations().is_none());
        assert_eq!(
            object.children().map(|x| x.value().as_str()),
            Some(
                "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/children"
            )
        );
    }

    #[test]
    fn deserialize_json_to_source_atom_cluster_without_children() {
        let json_value = json!({
            "ui": "9468002",
            "suppressible": false,
            "obsolete": false,
            "rootSource": "SNOMEDCT_US",
            "atomCount": 8,
            "cVMemberCount": 0,
            "relations": "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/relations",
            "ancestors": "https://uts-ws.nlm.nih.gov/rest/content/2016AA/source/SNOMEDCT_US/10934241000119100/ancestors",
            "children": "NONE",
            "name": "Closed fracture of carpal bone"
        });

        let object = serde_json::from_value::<SourceAtomCluster>(json_value).unwrap();
        assert_eq!(object.ui().as_str(), "9468002");
        assert!(!object.suppressible());
        assert!(!object.obsolete());
        assert_eq!(object.root_source().as_str(), "SNOMEDCT_US");
        assert_eq!(object.atom_count(), 8);
        assert_eq!(object.cv_member_count(), 0);
        assert_eq!(object.name().as_str(), "Closed fracture of carpal bone");
        assert_eq!(
            object.relations().map(|x| x.value().as_str()),
            Some(
                "https://uts-ws.nlm.nih.gov/rest/content/2026AB/source/SNOMEDCT_US/9468002/relations"
            )
        );
        assert!(object.children().is_none());
    }
}
