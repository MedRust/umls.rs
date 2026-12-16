//! MCP adapters for the existing UMLS client.
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock},
    schemars, tool, tool_handler, tool_router,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{num::NonZeroU64, sync::Arc};
use umls_client::{
    atom,
    children::Children,
    config::Config,
    core::{aui::Aui, cui::Cui},
    dto::{
        self,
        batch::Batch,
        display_name::{DisplayName, EmptyString},
        relation::{AtomClusterRelation, ClassType},
        source::SourceConcept,
    },
    info::Info,
    parent::Parent,
    relation::{self, Relation},
    search, types,
};
use umls_http::{WithoutClient, reqwest::Client};

use crate::ancestors::Ancestor;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct SearchArgs {
    /// Nonempty term to search, for example diabetes.
    query: String,
    /// One-based page number; defaults to 1.
    page: Option<u64>,
    /// Results per page, from 1 to 100; defaults to 25.
    page_size: Option<u64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct ConceptArgs {
    /// CUI consisting of C followed by seven digits, for example C0010200.
    cui: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct AtomInfoArgs {
    aui: String,
}

/// Represents a wrapper for a generic value.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Wrapper<T> {
    value: T,
}

impl<T> Wrapper<T> {
    /// Creates new [`Wrapper`] object.
    pub fn new(value: T) -> Self {
        Self { value }
    }

    /// Returns the wrapped value.
    pub fn value(&self) -> &T {
        &self.value
    }
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct AtomArgs {
    /// Concept Unique Identifier, for example C0010200.
    cui: String,
    /// One-based page number; defaults to 1.
    page: Option<u64>,
    /// Results per page, from 1 to 100; defaults to 25.
    page_size: Option<u64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct ConceptRelationArgs {
    cui: String,
    relation_labels: Vec<String>,
    additional_relation_labels: Vec<String>,
    include_obsolete: bool,
    include_suppressible: bool,
    source_vocabularies: Vec<String>,
    page_number: Option<u64>,
    page_size: Option<u64>,
}

/// Atom parent arguments.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AtomParentsArgs {
    aui: String,
    page_number: Option<u64>,
    page_size: Option<u64>,
}

/// Source-asserted parent argumnets.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourceAssertedParentArgs {
    source_vocabulary: String,
    code: String,
    page_number: Option<u64>,
    page_size: Option<u64>,
}

/// Source-asserted relation arguments.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SourceAssertedRelationArgs {
    source: String,
    code: String,
    include_obsolete: bool,
    include_suppressible: bool,
    labels: Vec<String>,
    additional_labels: Vec<String>,
    page_number: Option<u64>,
    page_size: Option<u64>,
}

impl SourceAssertedRelationArgs {
    /// Creates new [`SourceAssertedRelationArgs`] object.
    #[allow(clippy::too_many_arguments, dead_code)]
    pub fn new(
        source: String,
        code: String,
        include_obsolete: bool,
        include_suppressible: bool,
        labels: Vec<String>,
        additional_labels: Vec<String>,
        page_number: Option<u64>,
        page_size: Option<u64>,
    ) -> Self {
        Self {
            source,
            code,
            include_obsolete,
            include_suppressible,
            labels,
            additional_labels,
            page_number,
            page_size,
        }
    }
}

/// Represents UMLS MCP server.
#[derive(Clone)]
pub struct UmlsServer {
    config: Arc<Config>,
    client: Client,
}

fn pagination(
    page: Option<u64>,
    size: Option<u64>,
) -> Result<(NonZeroU64, NonZeroU64), &'static str> {
    let page = NonZeroU64::new(page.unwrap_or(1)).ok_or("page must be at least 1")?;
    let size = size.unwrap_or(25);
    if !(1..=100).contains(&size) {
        return Err("page_size must be between 1 and 100");
    }
    Ok((page, NonZeroU64::new(size).unwrap()))
}

fn failure(message: &str) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message)])
}

fn success<T: Serialize + ?Sized>(value: &T) -> CallToolResult {
    let Ok(value) = serde_json::to_string(value) else {
        return failure("Failed to serialize the response");
    };
    CallToolResult::success(vec![ContentBlock::text(value)])
}

#[tool_router]
impl UmlsServer {
    /// Creates new [`UmlsServer`] object.
    pub fn new(config: Config, client: Client) -> Self {
        Self {
            config: Arc::new(config),
            client,
        }
    }

    /// Search UMLS concepts.
    ///
    /// It's MCP tool that allow retrieving UMLS concepts for given search arguments. On success the
    /// method returns serialized JSON object. The object contains `results`, `page`, `page_size`,
    /// `page_count`, `has_next`, `version`.
    ///
    /// The results is a array of JSON objects. Each object contains `cui`, `name, `root_source`.
    ///
    /// The `page` is the current page number, `page_size` represents possible outer bound of
    /// content in the respective `results`. `page_count` is total number of page count. `has_next`
    /// adds decision making capabilities whether to fetch the next page or not.
    ///
    /// The `version` is UMLS version in which the data is retrieved from.
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Search UMLS concepts by term. Returns one page of concept identifiers and names; use get_concept for details."
    )]
    pub async fn search_concepts(
        &self,
        Parameters(args): Parameters<SearchArgs>,
    ) -> CallToolResult {
        let Ok(term) = args.query.parse() else {
            return failure("query must not be empty");
        };
        let (number, size) = match pagination(args.page, args.page_size) {
            Ok(value) => value,
            Err(message) => return failure(message),
        };

        let Ok(config) = umls_client::dto::search::concept::Config::<
            umls_client::dto::search::partial_search::NoPartial,
        >::builder()
        .input(umls_client::dto::search::Input::Atom(term))
        .build() else {
            return failure("Missing concept search input.");
        };

        let batch = umls_client::dto::batch::Batch::new(size, number, config);

        let response = search::Search::<WithoutClient, umls_client::types::Concept, _>::new(batch)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await;

        let Ok(response) = response else {
            return failure(
                "UMLS search failed; check credentials, service availability, and release configuration",
            );
        };
        let page = response.into_page();
        let results: Vec<_> = page
            .content()
            .list()
            .iter()
            .map(|item| {
                json!({
                    "cui": item.ui(), "name": item.name(), "root_source": item.root_source(),
                })
            })
            .collect();
        success(
            &json!({"results": results, "page": page.number().get(), "page_size": page.size().get(),
            "page_count": page.count().get(), "has_next": page.has_next(),
            "version": self.config.version().as_str()}),
        )
    }

    /// Retrieves concept information.
    ///
    /// It's MCP tool to retrieve UMLS concept information. On success method returns serialized
    /// JSON object in text content block in call tool result. The JSON object contains `cui`, `name`,
    /// `status`, `suppressible`, `atom_count`, `relation_count`, `date_added`,
    /// `major_revision_date`, `semantic_types`, `version`.
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Retrieve UMLS concept details by CUI, including name, status, semantic types, and atom count."
    )]
    pub async fn get_concept(&self, Parameters(args): Parameters<ConceptArgs>) -> CallToolResult {
        let Ok(cui) = Cui::new(&args.cui) else {
            return failure("cui must be C followed by seven digits");
        };
        let response = Info::new(cui)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await;
        let Ok(value) = response else {
            return failure(
                "UMLS concept lookup failed; check CUI, credentials, service availability, and release configuration",
            );
        };
        success(
            &json!({"cui": value.ui, "name": value.name, "status": value.status,
            "suppressible": value.suppressible, "atom_count": value.atom_count,
            "relation_count": value.relation_count, "date_added": value.date_added,
            "major_revision_date": value.major_revision_date,
            "semantic_types": value.semantic_types.iter().map(|item| &item.name).collect::<Vec<_>>(),
            "version": self.config.version().as_str()}),
        )
    }

    /// Retrieve UMLS atom information.
    ///
    /// It's MCP tool to retrieve UMLS Atom information. On success, the method return serialized
    /// [`umls_client::dto::atom::AtomResponse`] object in text content block of call tool result.
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Retrieve UMLS atom details by AUI, including name, root source vocabulary, is suppressible and/or obsolete, term type and langauge."
    )]
    pub async fn get_atom_info(
        &self,
        Parameters(args): Parameters<AtomInfoArgs>,
    ) -> CallToolResult {
        let Ok(display_name) = args.aui.parse() else {
            return failure("AUI should not be empty");
        };

        let Ok(aui) = Aui::new(display_name) else {
            return failure("Invalid aui format");
        };

        let response = Info::new(aui)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await;
        let Ok(value) = response else {
            return failure("UMLS atom lookup failed; check AUI, credentials, server availability");
        };

        success(&value)
    }

    /// Retrieve concept atoms.
    ///
    /// This MCP tool to fetch data atoms related to a concept. On success, the method returns
    /// tool result with serialized JSON text content block.
    ///
    /// The JSON object contains the following fields: `results`, `page`, `page_size`, `page_count`,
    /// `has_next`, `version`.
    ///
    /// The `page` is a current page number. The `page_size` is maximum results each page can
    /// contain. The `page_count` is the total number of pages. `has_next` indicates whether
    /// another page is available.
    ///
    /// The `version` is UMLS version in which the data is retrieved from.
    ///
    /// The `results` is array of JSON objects. Each object contains following fields: `aui`,
    /// `name`, `root_source`, `term_type`, `language`, `obsolete`, `suppressible`.
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Retrieve one page of source vocabulary atoms for a UMLS CUI, excluding obsolete and suppressible atoms."
    )]
    pub async fn get_concept_atoms(
        &self,
        Parameters(args): Parameters<AtomArgs>,
    ) -> CallToolResult {
        let Ok(cui) = Cui::new(&args.cui) else {
            return failure("cui must be C followed by seven digits");
        };
        let (number, size) = match pagination(args.page, args.page_size) {
            Ok(value) => value,
            Err(message) => return failure(message),
        };
        let response = atom::Config::builder(cui)
            .page_number(number)
            .page_size(size)
            .atoms::<types::atom::All>()
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await;
        let Ok(response) = response else {
            return failure(
                "UMLS atom lookup failed; check CUI, credentials, service availability, and release configuration",
            );
        };
        let page = response.into_page();
        let results: Vec<_> = page.content().list().iter().map(|item| json!({
            "aui": item.ui.as_ref(), "name": item.name.as_ref(), "root_source": item.root_source.as_ref(),
            "term_type": item.term_type.as_ref(), "language": item.language.as_ref(),
            "obsolete": item.obsolete, "suppressible": item.suppressible,
        })).collect();
        success(
            &json!({"results": results, "page": page.number().get(), "page_size": page.size().get(),
            "page_count": page.count(), "has_next": page.has_next(),
            "version": self.config.version().as_str()}),
        )
    }

    /// Retrieve relations for given concept.
    ///
    /// This MCP tool to fetch the relations of a concept. On success, the method returns tool
    /// result with serialized JSON text content block.
    ///
    /// The JSON is a array of JSON objects The object fields may very based on the class type.
    /// When class type is `ConceptRelation` the JSON object contains following fields:
    /// - ui: relation unique identifier
    /// - suppressible: whether the respective object is suppressible or not.
    /// - sourceUi: Source unique identifier if present.
    /// - obsolete: whether the respective object is obsolete or not.
    /// - sourceOriginated: whether respective object is source originated.
    /// - rootSource: The root source vocabulary of the respective relationship.
    /// - groupId: The group identifier where the relationship is belongs to if any.
    /// - attributeCount: The number of attributes.
    /// - relationLabel: UMLS relationship label.
    /// - additionalRelationLabel: UMLS semantic relationship label.
    /// - relatedId: The UMLS REST API url to get concept information.
    /// - relatedIdName: The human readable name of the respective relatedId.
    ///
    /// When class type is `AtomRelation` the JSON object contains following fields:
    /// - ui: relation unique identifier
    /// - suppressible: whether the respective object is suppressible or not.
    /// - sourceUi: Source unique identifier if present.
    /// - obsolete: whether the respective object is obsolete or not.
    /// - sourceOriginated: whether respective object is source originated.
    /// - rootSource: The root source vocabulary of the respective relationship.
    /// - groupId: The group identifier where the relationship is belongs to if any.
    /// - attributeCount: The number of attributes.
    /// - relatedFromId: The UMLS REST API url to get concept information.
    /// - relatedFromIdName: The human readable name of the respective relatedFromId.
    /// - relationLabel: UMLS relationship label.
    /// - additionalRelationLabel: UMLS semantic relationship label.
    /// - relatedId: The UMLS REST API url to get concept information.
    /// - relatedIdName: The human readable name of the respective relatedId.
    ///
    /// When class type is `AtomClusterRelation` the JSON object contains following fields:
    /// - ui: relation unique identifier
    /// - suppressible: whether the respective object is suppressible or not.
    /// - sourceUi: Source unique identifier if present.
    /// - obsolete: whether the respective object is obsolete or not.
    /// - sourceOriginated: whether respective object is source originated.
    /// - rootSource: The root source vocabulary of the respective relationship.
    /// - groupId: The group identifier where the relationship is belongs to if any.
    /// - attributeCount: The number of attributes.
    /// - relatedFromId: The UMLS REST API url to get concept information.
    /// - relatedFromIdName: The human readable name of the respective relatedFromId.
    /// - relationLabel: UMLS relationship label.
    /// - additionalRelationLabel: UMLS semantic relationship label.
    /// - relatedId: The UMLS REST API url to get concept information.
    /// - relatedIdName: The human readable name of the respective relatedId.
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Retrieve a page of concept relations with suppressibility, obsolete, source originated, \
            root source, related from id name, related id name, relation label, additional relation label. \
            The tool required CUI, relationship lables, additional relationship labels, include obsolete, \
            suppressible, source vocabularies and optional page number and page number. If not specified \
            return default page size(25) and default page number(1)."
    )]
    pub async fn get_concept_relations(
        &self,
        Parameters(args): Parameters<ConceptRelationArgs>,
    ) -> CallToolResult {
        let Ok(cui) = Cui::new(&args.cui) else {
            return failure("Invalid formated cui");
        };

        let (number, size) = match pagination(args.page_number, args.page_size) {
            Ok(value) => value,
            Err(message) => return failure(message),
        };

        let mut builder = relation::config::Config::builder().target(cui);

        if args.include_obsolete {
            builder = builder.include_obsolete();
        }

        if args.include_suppressible {
            builder = builder.include_suppressible();
        }

        let Ok(labels) = args
            .relation_labels
            .iter()
            .map(|x| x.parse())
            .collect::<Result<Vec<DisplayName>, _>>()
        else {
            return failure("Failed to create UMLS relationship labels.");
        };

        let Ok(additional_labels) = args
            .additional_relation_labels
            .iter()
            .map(|x| x.parse())
            .collect::<Result<Vec<DisplayName>, _>>()
        else {
            return failure("Failed to create UMLS additional relationship labels.");
        };

        let Ok(source_vocabularies) = args
            .source_vocabularies
            .iter()
            .map(|x| x.parse())
            .collect::<Result<Vec<DisplayName>, _>>()
        else {
            return failure("Failed to create UMLS source vocabularies.");
        };

        let Ok(config) = builder
            .labels(labels)
            .additional_labels(additional_labels)
            .source_vocabularies(source_vocabularies)
            .build()
        else {
            return failure("Failed to build concept relation configuration using arguments.");
        };

        let batch = Batch::new(size, number, config);

        let response = relation::Relation::new(batch)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await;

        let Ok(response) = response else {
            return failure(
                "UMLS relations lookup failed, check CUI, credentials, services availability",
            );
        };

        let page = response.into_page();

        let mut json_objects: Vec<Value> = Vec::new();
        for relation in page.content().list().iter().cloned() {
            match relation.class_type() {
                ClassType::ConceptRelation => {
                    let Ok(object) = relation.try_into_concept_relation() else {
                        return failure(
                            "Failed conversion from relation to concept relation object",
                        );
                    };
                    let json_object = json!({
                        "ui": object.ui(),
                        "suppressible": object.suppressible(),
                        "sourceUi": object.source_ui().map(|x| x.as_str()),
                        "obsolete": &object.obsolete(),
                        "sourceOriginated": &object.source_originated(),
                        "rootSource": object.root_source().as_str(),
                        "groupId": object.group_id().map(|x| x.as_str()),
                        "attributeCount": &object.attribute_count(),
                        "relationLabel": object.relation_label().as_str(),
                        "additionalRelationLabel": &object.additional_relation_label().map(|x| x.as_str()).unwrap_or(""),
                        "relatedId": object.related_id().value().as_str(),
                        "relatedIdName": object.related_id_name().as_str()
                    });
                    json_objects.push(json_object);
                }
                ClassType::AtomRelation => {
                    let Ok(object) = relation.try_into_atom_relation() else {
                        return failure("Failed conversion from relation to atom relation object");
                    };
                    let json_object = json!({
                        "ui": object.ui().as_str(),
                        "suppressible": object.suppressible(),
                        "sourceUi": object.source_ui().map(|x| x.as_str()),
                        "obsolete": &object.obsolete(),
                        "sourceOriginated": &object.source_originated(),
                        "rootSource": object.root_source().as_str(),
                        "groupId": object.group_id().map(|x| x.as_str()),
                        "attributeCount": &object.attribute_count(),
                        "relatedFromId": object.related_from_id().value().as_str(),
                        "relatedFromIdName": object.related_from_id_name().as_str(),
                        "relationLabel": object.relation_label().as_str(),
                        "additionalRelationLabel": &object.additional_relation_label().map(|x| x.as_str()).unwrap_or(""),
                        "relatedId": object.related_id().value().as_str(),
                        "relatedIdName": object.related_id_name().as_str()
                    });
                    json_objects.push(json_object);
                }
                ClassType::AtomClusterRelation => {
                    let Ok(object) = relation.try_into_atom_cluster_relation() else {
                        return failure(
                            "Failed conversion from relation to atom cluster relation object",
                        );
                    };
                    let json_object = json!({
                        "ui": object.ui().as_str(),
                        "suppressible": object.suppressible(),
                        "sourceUi": object.source_ui().map(|x| x.as_str()),
                        "obsolete": &object.obsolete(),
                        "sourceOriginated": &object.source_originated(),
                        "rootSource": object.root_source().as_str(),
                        "groupId": object.group_id().map(|x| x.as_str()),
                        "attributeCount": &object.attribute_count(),
                        "relatedFromId": object.related_from_id().value().as_str(),
                        "relatedFromIdName": object.related_from_id_name().as_str(),
                        "relationLabel": object.relation_label().as_str(),
                        "additionalRelationLabel": &object.additional_relation_label().map(|x| x.as_str()).unwrap_or(""),
                        "relatedId": object.related_id().value().as_str(),
                        "relatedIdName": object.related_id_name().as_str()
                    });
                    json_objects.push(json_object);
                }
                other => return failure(&format!("Unknown class type: {}", other)),
            }
        }

        success(&json_objects)
    }

    /// Retrieve UMLS atom parents.
    ///
    /// This MCP tool fetch UMLS atom parents. The method is to fetch the atom's immediate parent.
    /// On success, the method return tool result with serialized JSON text content block. The JSON
    /// is a array of [`umls_client::dto::atom::AtomResponse`] objects.
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Get known UMLS atom immediate parents. The tool requires UMLS AUI, optional \
            page size and number. If page size and number are not provided it's set to default which \
            is 25 page size and 1 page number. In return get the list of atom response with each atom's \
            suppressibility, obsolete, root source, term type language, name."
    )]
    pub async fn get_atom_parents(
        &self,
        Parameters(args): Parameters<AtomParentsArgs>,
    ) -> CallToolResult {
        let Ok(display_name) = args.aui.parse() else {
            return failure("Parse empty string");
        };

        let Ok(aui) = Aui::new(display_name) else {
            return failure("Invalid format UMLS atom unique identifier");
        };

        let (number, size) = match pagination(args.page_number, args.page_size) {
            Ok(value) => value,
            Err(message) => return failure(message),
        };

        let batch = Batch::new(size, number, aui);

        let Ok(response) = Parent::<types::Atom, _, _>::new(batch)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await
        else {
            return failure("Failed to return response");
        };

        success(response.into_content().list())
    }

    /// Retrieve source-asserted concept's immediate parents.
    ///
    /// This MCP tool on success returns tool result with serialized JSON text content block.
    ///
    /// The JSON is a array of JSON objects with following fields:
    /// - ui: source-asserted unique identifier
    /// - suppressible: whether the respective object is suppressible or not.
    /// - obsolete: whether the respective object is obsolete or not.
    /// - rootSource: The root source vocabulary of the respective source.
    /// - atomCount: total number of atoms.
    /// - cvMemberCount: Total number of content-view member count.
    /// - name: Human readable name of respective object.
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Get parents of source asserted concept or atoms. To get the requires source \
            vocabulary with respective code. and optional batch parameters page size and page number. \
            In response the tool return a list of parenents with ui, name, root source vocabulary, \
            atom count, content view members count, obsolete and suppressible."
    )]
    pub async fn get_source_asserted_concept_parents(
        &self,
        Parameters(args): Parameters<SourceAssertedParentArgs>,
    ) -> CallToolResult {
        let Ok(source) = args.source_vocabulary.parse() else {
            return failure("Empty source vocabulary");
        };

        let Ok(code) = args.code.parse() else {
            return failure("Empty code");
        };

        let (number, size) = match pagination(args.page_number, args.page_size) {
            Ok(value) => value,
            Err(message) => return failure(message),
        };

        let source_concept = SourceConcept::new(source, code);
        let batch = Batch::new(size, number, source_concept);

        let result = Parent::<types::Source, _, _>::new(batch)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await;

        let Ok(response) = result else {
            return failure("Failed to fetch source-asserted parents for identifier");
        };

        let value = response
            .into_content()
            .list()
            .iter()
            .map(|x| {
                json!({
                    "ui": x.ui(),
                    "suppressible": x.suppressible(),
                    "obsolete": x.obsolete(),
                    "rootSource": x.root_source(),
                    "atomCount": x.atom_count(),
                    "cVMemberCount": x.cv_member_count(),
                    "name": x.name()
                })
            })
            .collect::<Vec<Value>>();

        success(&value)
    }

    /// Retrieve source-asserted concept' relations.
    ///
    /// This MCP tool on success returns tool result with serialized JSON text content block.
    ///
    /// The JSON is a array of objects with following fields:
    /// - ui: relation unique identifier
    /// - suppressible: whether the respective object is suppressible or not.
    /// - sourceUi: Source unique identifier if present.
    /// - obsolete: whether the respective object is obsolete or not.
    /// - sourceOriginated: whether respective object is source originated.
    /// - rootSource: The root source vocabulary of the respective relationship.
    /// - groupId: The group identifier where the relationship is belongs to if any.
    /// - attributeCount: The number of attributes.
    /// - relatedFromIdName: The human readable name of the respective relatedFromId.
    /// - relationLabel: UMLS relationship label.
    /// - additionalRelationLabel: UMLS semantic relationship label.
    /// - relatedIdName: The human readable name of the respective relatedId.
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Get parents of source asserted concept or atoms. To get the requires source \
            vocabulary with respective code. and optional batch parameters page size and page number. \
            In response the tool return a list of parenents with ui, name, root source vocabulary, \
            atom count, content view members count, obsolete and suppressible."
    )]
    pub async fn get_source_asserted_concept_relations(
        &self,
        Parameters(args): Parameters<SourceAssertedRelationArgs>,
    ) -> CallToolResult {
        let Ok(source) = args.source.parse() else {
            return failure("Empty source vocabulary");
        };

        let Ok(code) = args.code.parse() else {
            return failure("Empty code");
        };

        let (number, size) = match pagination(args.page_number, args.page_size) {
            Ok(value) => value,
            Err(message) => return failure(message),
        };

        let Ok(labels) = args
            .labels
            .iter()
            .map(|x| x.parse::<DisplayName>())
            .collect::<Result<Vec<DisplayName>, EmptyString>>()
        else {
            return failure("Empty relaiton lable.");
        };

        let Ok(additional_labels) = args
            .additional_labels
            .iter()
            .map(|x| x.parse::<DisplayName>())
            .collect::<Result<Vec<DisplayName>, EmptyString>>()
        else {
            return failure("Empty additional relationship label");
        };

        let source_concept = SourceConcept::new(source, code);

        let mut builder = relation::config::Config::builder()
            .target(source_concept)
            .labels(labels)
            .additional_labels(additional_labels);

        if args.include_obsolete {
            builder = builder.include_obsolete();
        }

        if args.include_suppressible {
            builder = builder.include_suppressible();
        }

        let Ok(config) = builder.build() else {
            return failure("Invalid relation configuration");
        };
        let batch = Batch::new(size, number, config);

        let Ok(response) = Relation::<_, types::Source, _>::new(batch)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await
        else {
            return failure("HTTP request failed.");
        };

        let content = response.into_content();
        let is_content_relation_is_atom_cluster_relation = content
            .list()
            .iter()
            .all(|x| x.is_atom_cluster_relation_class_type());

        if !is_content_relation_is_atom_cluster_relation {
            return failure("Not all relations are atom cluster relation class type.");
        }

        let Ok(atom_cluster_relations) = content
            .into_list()
            .into_iter()
            .map(|x| x.try_into_atom_cluster_relation())
            .collect::<Result<Vec<AtomClusterRelation>, dto::relation::Error>>()
        else {
            return failure("Failed conversion to atom cluster relation");
        };

        let objects = atom_cluster_relations
            .iter()
            .map(|x| {
                json!({
                    "ui": x.ui(),
                    "suppressible": x.suppressible(),
                    "sourceUi": x.source_ui(),
                    "obsolete": x.obsolete(),
                    "sourceOriginated": x.source_originated(),
                    "rootSource": x.root_source(),
                    "groupId": x.group_id(),
                    "attributeCount": x.attribute_count(),
                    "relatedFromIdName": x.related_from_id_name(),
                    "relationLabel": x.relation_label(),
                    "additionalRelationLabel": x.additional_relation_label(),
                    "relatedIdName": x.related_id_name()
                })
            })
            .collect::<Vec<Value>>();

        success(&objects)
    }

    /// Retrieve UMLS atom children for given AUI.
    ///
    /// This MCP tool on success returns tool result with serialized JSON text content block.
    ///
    /// The JSON object with following fields:
    /// - pageSize: The number of content in the page.
    /// - pageNumber: The current page number.
    /// - pageCount: The total number of page count.
    /// - result: A list of JSON objects with following fields:
    ///   - ui: atom unique identifier
    ///   - sourceDescriptor: The source descriptor if not present return \"NONE\"
    ///   - suppressible: whether the respective object is suppressible or not in string format.
    ///   - obsolete: whether the respective object is obsolete or not in string format.
    ///   - rootSource: The root source vocabulary of the respective relationship.
    ///   - termType: A term type of respective object.
    ///   - language: The language abbreviation of the respective object.
    ///   - name: The human redable name of the respective ui."
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Get UMLS atom children for AUI, page size and page number.
It requires atom unique identifier(AUI). The AUI 8 to 9 character long starts with 'A' and
remaining digits. On success, the serialized JSON object has following fields:
- pageSize: The number of content in the page.
- pageNumber: The current page number.
- pageCount: The total number of page count.
- result: A list of JSON objects with following fields:
  - ui: atom unique identifier
  - sourceDescriptor: The source descriptor if not present return \"NONE\"
  - suppressible: whether the respective object is suppressible or not in string format.
  - obsolete: whether the respective object is obsolete or not in string format.
  - rootSource: The root source vocabulary of the respective relationship.
  - termType: A term type of respective object.
  - language: The language abbreviation of the respective object.
  - name: The human redable name of the respective ui."
    )]
    pub async fn atom_children(&self, Parameters(args): Parameters<Batch<Aui>>) -> CallToolResult {
        let Ok(response) = Children::<_, types::Atom, _>::new(args)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await
        else {
            return failure("Failed to fetch the atom children");
        };

        success(response.body())
    }

    /// Retrieves UMLS childen for given source concept.
    ///
    /// This MCP tool on success returns tool result with serialized JSON text content block.
    ///
    /// The serialized JSON is list of object with following fields:
    /// - ui: Source unique identifier
    /// - name: Non-empty human readable name of respective ui.
    /// - rootSource: The source vocabulary name which the ui belongs to.
    /// - suppressible: Indicate the respective ui is suppressible.
    /// - obsolete: Indicate the respective ui is obsolete.
    /// - atomCount: Total number of atoms for respective ui.
    /// - cvMemberCount: Total number of content view member count.
    /// - relations: The source-asserted relations url (without any query parameters).
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Get UMLS source concept children for source and code. The default page size
and number is 25 and 1 respectively. On success return serialized JSON list of object with following
fields:
- ui: Source unique identifier
- name: Non-empty human readable name of respective ui.
- rootSource: The source vocabulary name which the ui belongs to.
- suppressible: Indicate the respective ui is suppressible.
- obsolete: Indicate the respective ui is obsolete.
- atomCount: Total number of atoms for respective ui.
- cvMemberCount: Total number of content view member count.
- relations: The source-asserted relations url (without any query parameters)."
    )]
    pub async fn source_asserted_concept_children(
        &self,
        Parameters(args): Parameters<SourceConcept>,
    ) -> CallToolResult {
        let Ok(response) = Children::<_, types::Source, _>::new(args)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await
        else {
            return failure("Failed fetch to source concept response.");
        };

        success(&response.into_content())
    }

    /// Retrieves UMLS childen for given source concept.
    ///
    /// This MCP tool on success returns tool result with serialized JSON text content block.
    ///
    /// The serialized JSON is a object with following fields:
    /// - pageSize: The maximum number of content in the page.
    /// - pageNumber: The current page number.
    /// - pageCount: The total number of pages.
    /// - result: A list of object with following fields:
    /// - ui: Source unique identifier
    /// - name: Non-empty human readable name of respective ui.
    /// - root_source: The source vocabulary name which the ui belongs to.
    /// - suppressible: Indicate the respective ui is suppressible.
    /// - obsolete: Indicate the respective ui is obsolete.
    /// - atom_count: Total number of atoms for respective ui.
    /// - cv_member_count: Total number of content view member count.
    /// - relations: The source-asserted relations url (without any query parameters).
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Get UMLS source concept children for source, code, page size and number. On
success return serialized JSON object with following fields:
- pageSize: The maximum number of content in the page.
- pageNumber: The current page number.
- pageCount: The total number of pages.
- result: A list of object with following fields:
    - ui: Source unique identifier
    - name: Non-empty human readable name of respective ui.
    - root_source: The source vocabulary name which the ui belongs to.
    - suppressible: Indicate the respective ui is suppressible.
    - obsolete: Indicate the respective ui is obsolete.
    - atom_count: Total number of atoms for respective ui.
    - cv_member_count: Total number of content view member count.
    - relations: The source-asserted relations url (without any query parameters)."
    )]
    pub async fn source_asserted_concept_children_in_batches(
        &self,
        Parameters(args): Parameters<Batch<SourceConcept>>,
    ) -> CallToolResult {
        let Ok(response) = Children::<_, types::Source, _>::new(args)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await
        else {
            return failure("Failed to fetch source-asserted concept children.");
        };

        success(response.body())
    }

    /// Retrieve UMLS atom ancestors for given AUI.
    ///
    /// This MCP tool on success returns tool result with serialized JSON text content block.
    ///
    /// The JSON object with following fields:
    /// - pageSize: The number of content in the page.
    /// - pageNumber: The current page number.
    /// - pageCount: The total number of page count.
    /// - result: A list of JSON objects with following fields:
    ///   - ui: atom unique identifier
    ///   - sourceDescriptor: The source descriptor if not present return \"NONE\"
    ///   - suppressible: whether the respective object is suppressible or not in string format.
    ///   - obsolete: whether the respective object is obsolete or not in string format.
    ///   - rootSource: The root source vocabulary of the respective relationship.
    ///   - termType: A term type of respective object.
    ///   - language: The language abbreviation of the respective object.
    ///   - name: The human redable name of the respective ui."
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Fetches UMLS atom ancestors for Atom Unique Identifier(AUI). On success
     return serialized JSON object with following fields:

     - pageSize: The number of content in the page.
     - pageNumber: The current page number.
     - pageCount: The total number of page count.
     - result: A list of JSON objects with following fields:
       - ui: atom unique identifier
       - sourceDescriptor: The source descriptor if not present return \"NONE
       - suppressible: whether the respective object is suppressible or not in string format.
       - obsolete: whether the respective object is obsolete or not in string format.
       - rootSource: The root source vocabulary of the respective relationship.
       - termType: A term type of respective object.
       - language: The language abbreviation of the respective object.
       - name: The human redable name of the respective ui.
     "
    )]
    pub async fn fetch_atom_ancestors_by_aui(
        &self,
        Parameters(args): Parameters<Wrapper<Aui>>,
    ) -> CallToolResult {
        let Ok(response) = Ancestor::<_, types::Atom, _>::new(args.value)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await
        else {
            return failure("Failed to fetch atom ancestors.");
        };

        success(&response)
    }

    /// Retrieve UMLS atom ancestors for given AUI, page number and size.
    ///
    /// This MCP tool on success returns tool result with serialized JSON text content block.
    ///
    /// The JSON object with following fields:
    /// - pageSize: The number of content in the page.
    /// - pageNumber: The current page number.
    /// - pageCount: The total number of page count.
    /// - result: A list of JSON objects with following fields:
    ///   - ui: atom unique identifier
    ///   - sourceDescriptor: The source descriptor if not present return \"NONE\"
    ///   - suppressible: whether the respective object is suppressible or not in string format.
    ///   - obsolete: whether the respective object is obsolete or not in string format.
    ///   - rootSource: The root source vocabulary of the respective relationship.
    ///   - termType: A term type of respective object.
    ///   - language: The language abbreviation of the respective object.
    ///   - name: The human redable name of the respective ui."
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Fetches UMLS atom ancestors for Atom Unique Identifier(AUI), page number and
     size. On success return serialized JSON object with following fields:

     - pageSize: The number of content in the page.
     - pageNumber: The current page number.
     - pageCount: The total number of page count.
     - result: A list of JSON objects with following fields:
       - ui: atom unique identifier
       - sourceDescriptor: The source descriptor if not present return \"NONE\"
       - suppressible: whether the respective object is suppressible or not in string format.
       - obsolete: whether the respective object is obsolete or not in string format.
       - rootSource: The root source vocabulary of the respective relationship.
       - termType: A term type of respective object.
       - language: The language abbreviation of the respective object.
       - name: The human redable name of the respective ui.
     "
    )]
    pub async fn fetch_atom_ancestors_by_batch(
        &self,
        Parameters(args): Parameters<Batch<Aui>>,
    ) -> CallToolResult {
        let Ok(response) = Ancestor::<_, types::Atom, _>::new(args)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await
        else {
            return failure("Failed to fetch atom ancestors.");
        };

        success(&response)
    }

    /// Retrieve UMLS atom ancestors for given AUI, page number and size.
    ///
    /// This MCP tool on success returns tool result with serialized JSON text content block.
    ///
    /// The JSON object with following fields:
    /// - pageSize: The number of content in the page.
    /// - pageNumber: The current page number.
    /// - pageCount: The total number of page count.
    /// - result: A list of JSON objects with following fields:
    ///   - ui: atom unique identifier
    ///   - sourceDescriptor: The source descriptor if not present return \"NONE\"
    ///   - suppressible: whether the respective object is suppressible or not in string format.
    ///   - obsolete: whether the respective object is obsolete or not in string format.
    ///   - rootSource: The root source vocabulary of the respective relationship.
    ///   - termType: A term type of respective object.
    ///   - language: The language abbreviation of the respective object.
    ///   - name: The human redable name of the respective ui.
    ///   - atomCount: The number atom's for respective ui.
    ///   - cvMemberCount: The number of content view member count for respective ui.
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Fetches UMLS source-asserted concept ancestors for Atom Unique
     Identifier(AUI). On success return serialized JSON object with following fields:

     - pageSize: The number of content in the page.
     - pageNumber: The current page number.
     - pageCount: The total number of page count.
     - result: A list of JSON objects with following fields:
       - ui: atom unique identifier
       - suppressible: whether the respective object is suppressible or not in string format.
       - obsolete: whether the respective object is obsolete or not in string format.
       - rootSource: The root source vocabulary of the respective relationship.
       - termType: A term type of respective object.
       - language: The language abbreviation of the respective object.
       - name: The human redable name of the respective ui.
       - atomCount: The number atom's for respective ui.
       - cvMemberCount: The number of content view member count for respective ui.
     "
    )]
    pub async fn fetch_source_asserted_concept_ancestors(
        &self,
        Parameters(args): Parameters<SourceConcept>,
    ) -> CallToolResult {
        let Ok(response) = Ancestor::<_, types::Source, _>::new(args)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await
        else {
            return failure("Failed to fetch source-asserted concept ancestors");
        };

        success(&response)
    }

    /// Retrieve UMLS atom ancestors for given AUI, page number and size.
    ///
    /// This MCP tool on success returns tool result with serialized JSON text content block.
    ///
    /// The JSON object with following fields:
    /// - pageSize: The number of content in the page.
    /// - pageNumber: The current page number.
    /// - pageCount: The total number of page count.
    /// - result: A list of JSON objects with following fields:
    ///   - ui: atom unique identifier
    ///   - sourceDescriptor: The source descriptor if not present return \"NONE\"
    ///   - suppressible: whether the respective object is suppressible or not in string format.
    ///   - obsolete: whether the respective object is obsolete or not in string format.
    ///   - rootSource: The root source vocabulary of the respective relationship.
    ///   - termType: A term type of respective object.
    ///   - language: The language abbreviation of the respective object.
    ///   - name: The human redable name of the respective ui.
    ///   - atomCount: The number atom's for respective ui.
    ///   - cvMemberCount: The number of content view member count for respective ui.
    #[tool(
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        ),
        description = "Fetches UMLS source-asserted concept ancestors for Atom Unique
     Identifier(AUI). On success return serialized JSON object with following fields:

     - pageSize: The number of content in the page.
     - pageNumber: The current page number.
     - pageCount: The total number of page count.
     - result: A list of JSON objects with following fields:
       - ui: atom unique identifier
       - suppressible: whether the respective object is suppressible or not in string format.
       - obsolete: whether the respective object is obsolete or not in string format.
       - rootSource: The root source vocabulary of the respective relationship.
       - termType: A term type of respective object.
       - language: The language abbreviation of the respective object.
       - name: The human redable name of the respective ui.
       - atomCount: The number atom's for respective ui.
       - cvMemberCount: The number of content view member count for respective ui.
     "
    )]
    pub async fn fetch_source_asserted_concept_ancestors_in_batch(
        &self,
        Parameters(args): Parameters<Batch<SourceConcept>>,
    ) -> CallToolResult {
        let Ok(response) = Ancestor::<_, types::Source, _>::new(args)
            .with_client(self.client.clone())
            .fetch(&self.config)
            .await
        else {
            return failure("Failed to fetch source-asserted concept ancestors");
        };

        success(&response)
    }
}

#[tool_handler(
    name = "umls-mcp",
    version = "0.1.0",
    instructions = "Search UMLS terminology and retrieve concepts or source atoms. Use CUIs from search results for lookups. Paginated tools fetch one page per call."
)]
impl rmcp::ServerHandler for UmlsServer {}

/// FIXME: Move test to integration tests.
#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::prelude::*;
    use serde_json::Value;
    use umls_client::dto::atom::AtomResponse;

    fn server(base_url: &str) -> UmlsServer {
        let config = Config::builder("secret-test-key")
            .base_url(base_url.parse().unwrap())
            .build()
            .unwrap();
        UmlsServer::new(config, Client::default())
    }

    fn body(result: CallToolResult) -> Value {
        assert!(!result.is_error.unwrap_or(false));
        serde_json::from_str(&result.content[0].as_text().unwrap().text).unwrap()
    }

    #[tokio::test]
    async fn search_preserves_prefix_and_returns_page_metadata() {
        let mock_server = MockServer::start_async().await;
        let mock = mock_server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/rest/search/current")
                    .query_param("apiKey", "secret-test-key")
                    .query_param("string", "cough")
                    .query_param("pageNumber", "2")
                    .query_param("pageSize", "1");
                then.status(200)
                    .header("CONTENT-TYPE", "application/json")
                    .json_body(json!({"pageNumber": 2, "pageSize": 1,
                "result": {"classType": "searchResults", "recCount": 3, "results": [{"ui": "C0010200", "name": "Cough",
                "rootSource": "SNOMEDCT_US", "semanticTypes": ["Sign or Symptom"], "uri": "https://example.com/concept"}]}}));
            })
            .await;
        let result = server(&format!("{}/rest", mock_server.base_url()))
            .search_concepts(Parameters(SearchArgs {
                query: "cough".into(),
                page: Some(2),
                page_size: Some(1),
            }))
            .await;
        let value = body(result);
        assert_eq!(value["results"][0]["cui"], "C0010200");
        assert_eq!(value["page"], 2);
        assert_eq!(value["page_count"], 3);
        assert_eq!(value["has_next"], true);
        mock.assert_async().await;
    }

    #[tokio::test]
    async fn invalid_inputs_do_not_reach_upstream() {
        let server = server("http://127.0.0.1:1/rest");
        for (page, page_size) in [(Some(0), None), (None, Some(0)), (None, Some(101))] {
            let result = server
                .search_concepts(Parameters(SearchArgs {
                    query: "cough".into(),
                    page,
                    page_size,
                }))
                .await;
            assert_eq!(result.is_error, Some(true));
        }
        let result = server
            .get_concept(Parameters(ConceptArgs {
                cui: "invalid".into(),
            }))
            .await;
        assert_eq!(result.is_error, Some(true));
    }

    #[tokio::test]
    async fn mcp_handshake_discovers_tools_and_routes_validation_errors() {
        use rmcp::{ServiceExt, model::CallToolRequestParams};
        let (client_io, server_io) = tokio::io::duplex(65536);
        let task = tokio::spawn(async move {
            server("http://127.0.0.1:1/rest")
                .serve(server_io)
                .await
                .unwrap()
        });
        let client = ().serve(client_io).await.unwrap();
        let server = task.await.unwrap();
        let tools = client.list_all_tools().await.unwrap();
        let names: Vec<_> = tools.iter().map(|tool| tool.name.as_ref()).collect();
        for name in ["search_concepts", "get_concept", "get_concept_atoms"] {
            assert!(names.contains(&name));
        }
        let response = client
            .call_tool(
                CallToolRequestParams::new("get_concept")
                    .with_arguments(json!({"cui": "invalid"}).as_object().unwrap().clone()),
            )
            .await
            .unwrap();
        assert_eq!(response.is_error, Some(true));
        client.cancel().await.unwrap();
        server.cancel().await.unwrap();
    }

    #[tokio::test]
    async fn atoms_return_source_terms_and_page_count() {
        let mock_server = MockServer::start_async().await;
        let mock = mock_server.mock_async(|when, then| {
            when.method(GET).path("/rest/content/current/CUI/C0010200/atoms")
                .header("ACCEPT", "application/json")
                .query_param("pageSize", "1");
            then.status(200).header("CONTENT-TYPE", "application/json").json_body(json!({"pageNumber": 1, "pageSize": 1, "pageCount": 2,
                "result": [{"ui": "A1234567", "name": "Cough", "rootSource": "MSH",
                    "termType": "MH", "language": "ENG", "obsolete": "false", "suppressible": "false"}]}));
        }).await;
        let result = server(&format!("{}/rest", mock_server.base_url()))
            .get_concept_atoms(Parameters(AtomArgs {
                cui: "C0010200".into(),
                page: None,
                page_size: Some(1),
            }))
            .await;
        let value = body(result);
        assert_eq!(value["results"][0]["root_source"], "MSH");
        assert_eq!(value["page_count"], 2);
        assert_eq!(value["has_next"], true);
        mock.assert_async().await;
    }

    #[tokio::test]
    async fn concept_details_use_configured_release() {
        let mock_server = MockServer::start_async().await;
        let mock = mock_server.mock_async(|when, then| {
            when.method(GET).header("ACCEPT", "application/json").path("/rest/content/2024AB/CUI/C0010200");
            then.status(200).header("CONTENT-TYPE", "application/json").json_body(json!({"pageSize": 25, "pageNumber": 1, "pageCount": 1, "result": {
                "classType": "Concept", "ui": "C0010200", "name": "Cough",
                "suppressible": false, "status": "R", "dateAdded": "01-01-1990",
                "majorRevisionDate": "01-01-2024", "semanticTypes": [{"name": "Sign or Symptom", "uri": "NONE"}],
                "atomCount": 2, "attributeCount": 0, "cvMemberCount": 0, "relationCount": 1,
                "atoms": format!("{}/content/current/CUI/C0155502/atoms", mock_server.base_url()), "definitions": "NONE", "relations": "NONE", "defaultPreferredAtom": format!("{}/content/current/CUI/C0155502/atoms/preferred", mock_server.base_url())
            }}));
        }).await;
        let config = Config::builder("secret-test-key")
            .try_version("2024AB")
            .unwrap()
            .base_url(format!("{}/rest", mock_server.base_url()).parse().unwrap())
            .build()
            .unwrap();
        let server = UmlsServer::new(config, Client::default());
        let value = body(
            server
                .get_concept(Parameters(ConceptArgs {
                    cui: "C0010200".into(),
                }))
                .await,
        );
        assert_eq!(value["name"], "Cough");
        assert_eq!(value["semantic_types"][0], "Sign or Symptom");
        assert_eq!(value["version"], "2024AB");
        mock.assert_async().await;
    }

    #[tokio::test]
    async fn upstream_errors_do_not_expose_credentials() {
        let mock_server = MockServer::start_async().await;
        let mock = mock_server
            .mock_async(|when, then| {
                when.method(GET).path("/rest/content/current/CUI/C0010200");
                then.status(401).body("secret-test-key");
            })
            .await;
        let result = server(&format!("{}/rest", mock_server.base_url()))
            .get_concept(Parameters(ConceptArgs {
                cui: "C0010200".into(),
            }))
            .await;
        assert_eq!(result.is_error, Some(true));
        assert!(
            !serde_json::to_string(&result)
                .unwrap()
                .contains("secret-test-key")
        );
        mock.assert_async().await;
    }

    #[tokio::test]
    async fn returns_atom_information() {
        let mock_server = MockServer::start_async().await;

        let mock = mock_server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/content/current/AUI/A8345234")
                    .header("ACCEPT", "application/json")
                .query_param_exists("apiKey");
            then.status(200)
                    .header("CONTENT-TYPE", "application/json")
            .json_body(json!({
                "pageSize": 25,
                "pageNumber": 1,
                "pageCount": 1,
                "result": {
                    "classType": "Atom",
                    "ui": "A8345234",
                    "sourceDescriptor": "https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/ICD9CM/386.11",
                    "sourceConcept": "NONE",
                    "concept": "https://uts-ws.nlm.nih.gov/rest/content/2026AA/CUI/C0155502",
                    "suppressible": "false",
                    "obsolete": "false",
                    "rootSource": "ICD9CM",
                    "termType": "PT",
                    "code": "https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/ICD9CM/386.11",
                    "language": "ENG",
                    "name": "Benign paroxysmal positional vertigo",
                    "ancestors": "NONE",
                    "descendants": "NONE",
                    "attributes": "NONE",
                    "relations": "https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A8345234/relations",
                    "children": "NONE",
                    "parents": "NONE"
                }
            }));
        })
        .await;

        let result = server(&mock_server.base_url())
            .get_atom_info(Parameters(AtomInfoArgs {
                aui: "A8345234".into(),
            }))
            .await;

        assert!(!result.is_error.unwrap_or(false));
        let response =
            serde_json::from_str::<AtomResponse>(&result.content[0].as_text().unwrap().text)
                .unwrap();

        assert_eq!(response.ui.as_str(), "A8345234");
        assert_eq!(
            response.name.as_str(),
            "Benign paroxysmal positional vertigo"
        );
        assert_eq!(response.language.as_str(), "ENG");
        assert_eq!(response.term_type.as_str(), "PT");
        assert_eq!(response.root_source.as_str(), "ICD9CM");
        assert!(!response.suppressible);
        assert!(!response.obsolete);

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn return_concept_relations() -> Result<(), Box<dyn std::error::Error>> {
        let mock_server = MockServer::start_async().await;
        let mock = mock_server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/content/current/CUI/C0010200/relations")
                    .header("ACCEPT", "application/json")
                    .query_param_exists("apiKey")
                    .query_param("pageNumber", "1")
                    .query_param("pageSize", "25");
                then.status(200).header("CONTENT-TYPE", "application/json").json_body(json!({
                    "pageSize": 25,
                    "pageNumber": 1,
                    "pageCount": 74,
                    "result": [
                        {
                            "ui": "R117544592",
                            "suppressible": false,
                            "sourceUi": "NONE",
                            "obsolete": false,
                            "sourceOriginated": false,
                            "rootSource": "MEDCIN",
                            "groupId": "NONE",
                            "attributeCount": 0,
                            "classType": "AtomClusterRelation",
                            "relatedFromId": "https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/MEDCIN/247",
                            "relatedFromIdName": "cough",
                            "relationLabel": "PAR",
                            "additionalRelationLabel": "inverse_isa",
                            "relatedId": "https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/MEDCIN/1512",
                            "relatedIdName": "cough causes awakening from sleep"
                        },
                    ]
                }));
            })
            .await;

        let result = server(&mock_server.base_url())
            .get_concept_relations(Parameters(ConceptRelationArgs {
                cui: "C0010200".into(),
                relation_labels: Vec::new(),
                additional_relation_labels: Vec::new(),
                include_obsolete: false,
                include_suppressible: false,
                source_vocabularies: Vec::new(),
                page_number: Some(1),
                page_size: Some(25),
            }))
            .await;

        assert!(!result.is_error.unwrap_or(false));
        let text = result.content[0].as_text().unwrap().text.clone();
        println!("{}", text.as_str());
        _ = serde_json::to_value(text)?;

        mock.assert_async().await;

        Ok(())
    }

    #[tokio::test]
    async fn return_atom_parents() -> Result<(), Box<dyn std::error::Error>> {
        let mock_server = MockServer::start_async().await;
        let mock = mock_server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/content/current/AUI/A10134087/parents")
                    .header("ACCEPT", "application/json")
                    .query_param_exists("apiKey");

                then.status(200).header("CONTENT-TYPE", "application/json").json_body(json!({"pageSize":25,"pageNumber":1,"result":[{"classType":"Atom","ui":"A19720766","sourceDescriptor":"NONE","sourceConcept":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/HL7V3.0/2.16.840.1.113883.5.112","concept":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/CUI/C0013153","suppressible":"false","obsolete":"false","rootSource":"HL7V3.0","termType":"CSY","code":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/HL7V3.0-V-HL7V3.0/RouteOfAdministration","language":"ENG","name":"RouteOfAdministration","ancestors":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A19720766/ancestors","descendants":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A19720766/descendants","attributes":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A19720766/attributes","relations":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A19720766/relations","children":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A19720766/children","parents":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/AUI/A19720766/parents"}],"pageCount":1}));
            })
            .await;

        let base_url = mock_server.base_url();

        let result = server(&base_url)
            .get_atom_parents(Parameters(AtomParentsArgs {
                aui: "A10134087".to_string(),
                page_number: Some(1),
                page_size: Some(25),
            }))
            .await;

        assert!(!result.is_error.unwrap_or(false));
        let text = result.content[0].as_text().unwrap().text.clone();
        println!("{}", text.as_str());
        _ = serde_json::from_str::<Vec<AtomResponse>>(&text).unwrap();

        mock.assert_async().await;

        Ok(())
    }

    #[tokio::test]
    async fn return_source_asserted_atom_concepts() -> Result<(), Box<dyn std::error::Error>> {
        let mock_server = MockServer::start_async().await;
        let mock = mock_server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/content/current/source/SNOMEDCT_US/9468002/parents")
                    .query_param_exists("apiKey")
                    .query_param("pageSize", "1")
                    .query_param("pageNumber", "1");

                then.status(200)
                    .header("CONTENT-TYPE", "application/json")
                    .json_body(json!({"pageSize":1,"pageNumber":1,"result":[{"classType":"SourceAtomCluster","ui":"82065001","suppressible":false,"obsolete":false,"rootSource":"SNOMEDCT_US","atomCount":7,"cVMemberCount":0,"attributes":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/attributes","atoms":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/atoms","ancestors":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/ancestors","parents":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/parents","children":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/children","descendants":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/descendants","relations":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/relations","definitions":"NONE","concepts":"https://uts-ws.nlm.nih.gov/rest/search/2026AA?string=82065001&sabs=SNOMEDCT_US&searchType=exact&inputType=sourceUi","defaultPreferredAtom":"https://uts-ws.nlm.nih.gov/rest/content/2026AA/source/SNOMEDCT_US/82065001/atoms/preferred","name":"Fracture of carpal bone"}],"pageCount":2}));
            })
            .await;

        let result = server(&mock_server.base_url())
            .get_source_asserted_concept_parents(Parameters(SourceAssertedParentArgs {
                source_vocabulary: "SNOMEDCT_US".into(),
                code: "9468002".into(),
                page_number: Some(1),
                page_size: Some(1),
            }))
            .await;

        let body = body(result);

        assert!(body.is_array());
        let array = body.as_array().unwrap();
        let first = array.first().unwrap();
        assert!(first.is_object());
        assert_eq!(first["ui"], "82065001");
        assert_eq!(first["name"], "Fracture of carpal bone");
        assert!(!first["suppressible"].as_bool().unwrap());
        assert!(!first["obsolete"].as_bool().unwrap());
        assert_eq!(first["rootSource"], "SNOMEDCT_US");
        assert_eq!(first["atomCount"].as_u64().unwrap(), 7);
        assert_eq!(first["cVMemberCount"].as_u64().unwrap(), 0);

        mock.assert_async().await;
        Ok(())
    }
}
