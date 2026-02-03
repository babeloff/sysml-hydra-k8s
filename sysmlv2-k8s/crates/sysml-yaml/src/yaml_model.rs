//! YAML-friendly representations of SysML interchange types
//!
//! This module provides serde-serializable wrapper types that convert
//! syster's interchange Model/Element types to a human-readable YAML format.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use syster::interchange::{
    Element, ElementId, ElementKind, Model, ModelMetadata, Relationship, RelationshipKind,
};
use syster::interchange::model::{PropertyValue, Visibility};

use crate::error::ConversionError;

/// YAML-serializable model representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlModel {
    /// Model metadata
    #[serde(default, skip_serializing_if = "YamlModelMetadata::is_empty")]
    pub metadata: YamlModelMetadata,
    /// Root elements (packages)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roots: Vec<String>,
    /// All elements indexed by ID
    pub elements: IndexMap<String, YamlElement>,
    /// All relationships
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relationships: Vec<YamlRelationship>,
}

/// YAML-serializable model metadata
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct YamlModelMetadata {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sysml_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
}

impl YamlModelMetadata {
    pub fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.version.is_none()
            && self.sysml_version.is_none()
            && self.description.is_none()
            && self.uri.is_none()
            && self.tool.is_none()
    }
}

/// YAML-serializable element representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlElement {
    /// Element metatype
    pub kind: String,
    /// Element name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Short name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    /// Fully qualified name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qualified_name: Option<String>,
    /// Owner element ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Owned element IDs
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owned_elements: Vec<String>,
    /// Documentation text
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documentation: Option<String>,
    /// Is abstract
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_abstract: bool,
    /// Visibility
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<String>,
    /// Custom properties
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub properties: IndexMap<String, YamlPropertyValue>,
}

/// YAML-serializable property value
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum YamlPropertyValue {
    String(String),
    Integer(i64),
    Real(f64),
    Boolean(bool),
    Reference(String),
    List(Vec<YamlPropertyValue>),
}

/// YAML-serializable relationship
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlRelationship {
    /// Relationship ID
    pub id: String,
    /// Relationship kind
    pub kind: String,
    /// Source element ID
    pub source: String,
    /// Target element ID
    pub target: String,
    /// Owner element ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

// ============================================================================
// Conversion from syster types to YAML types
// ============================================================================

impl From<&Model> for YamlModel {
    fn from(model: &Model) -> Self {
        let metadata = YamlModelMetadata::from(&model.metadata);

        let roots: Vec<String> = model.roots.iter().map(|id| id.as_str().to_string()).collect();

        let elements: IndexMap<String, YamlElement> = model
            .elements
            .iter()
            .map(|(id, elem)| (id.as_str().to_string(), YamlElement::from(elem)))
            .collect();

        let relationships: Vec<YamlRelationship> = model
            .relationships
            .iter()
            .map(YamlRelationship::from)
            .collect();

        YamlModel {
            metadata,
            roots,
            elements,
            relationships,
        }
    }
}

impl From<&ModelMetadata> for YamlModelMetadata {
    fn from(meta: &ModelMetadata) -> Self {
        YamlModelMetadata {
            name: meta.name.clone(),
            version: meta.version.clone(),
            sysml_version: meta.sysml_version.clone(),
            description: meta.description.clone(),
            uri: meta.uri.clone(),
            tool: meta.tool.clone(),
        }
    }
}

impl From<&Element> for YamlElement {
    fn from(elem: &Element) -> Self {
        YamlElement {
            kind: format!("{:?}", elem.kind),
            name: elem.name.as_ref().map(|s| s.to_string()),
            short_name: elem.short_name.as_ref().map(|s| s.to_string()),
            qualified_name: elem.qualified_name.as_ref().map(|s| s.to_string()),
            owner: elem.owner.as_ref().map(|id| id.as_str().to_string()),
            owned_elements: elem
                .owned_elements
                .iter()
                .map(|id| id.as_str().to_string())
                .collect(),
            documentation: elem.documentation.as_ref().map(|s| s.to_string()),
            is_abstract: elem.is_abstract,
            visibility: Some(format!("{:?}", elem.visibility)),
            properties: elem
                .properties
                .iter()
                .map(|(k, v)| (k.to_string(), YamlPropertyValue::from(v)))
                .collect(),
        }
    }
}

impl From<&PropertyValue> for YamlPropertyValue {
    fn from(value: &PropertyValue) -> Self {
        match value {
            PropertyValue::String(s) => YamlPropertyValue::String(s.to_string()),
            PropertyValue::Integer(i) => YamlPropertyValue::Integer(*i),
            PropertyValue::Real(r) => YamlPropertyValue::Real(*r),
            PropertyValue::Boolean(b) => YamlPropertyValue::Boolean(*b),
            PropertyValue::Reference(id) => YamlPropertyValue::Reference(id.as_str().to_string()),
            PropertyValue::List(items) => {
                YamlPropertyValue::List(items.iter().map(YamlPropertyValue::from).collect())
            }
        }
    }
}

impl From<&Relationship> for YamlRelationship {
    fn from(rel: &Relationship) -> Self {
        YamlRelationship {
            id: rel.id.as_str().to_string(),
            kind: format!("{:?}", rel.kind),
            source: rel.source.as_str().to_string(),
            target: rel.target.as_str().to_string(),
            owner: rel.owner.as_ref().map(|id| id.as_str().to_string()),
        }
    }
}

// ============================================================================
// Conversion from YAML types back to syster types
// Using functions instead of trait impls to avoid orphan rule issues
// ============================================================================

impl YamlModel {
    /// Convert this YamlModel to a syster Model
    pub fn to_model(&self) -> Result<Model, ConversionError> {
        let metadata = self.metadata.to_model_metadata();

        let roots: Vec<ElementId> = self.roots.iter().map(|s| ElementId::from(s.as_str())).collect();

        let mut elements = IndexMap::new();
        for (id_str, yaml_elem) in &self.elements {
            let id = ElementId::from(id_str.as_str());
            let elem = yaml_elem.to_element(id_str)?;
            elements.insert(id, elem);
        }

        let relationships: Vec<Relationship> = self
            .relationships
            .iter()
            .map(|r| r.to_relationship())
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Model {
            elements,
            relationships,
            roots,
            metadata,
        })
    }
}

impl YamlModelMetadata {
    /// Convert to syster ModelMetadata
    pub fn to_model_metadata(&self) -> ModelMetadata {
        ModelMetadata {
            name: self.name.clone(),
            version: self.version.clone(),
            sysml_version: self.sysml_version.clone(),
            description: self.description.clone(),
            uri: self.uri.clone(),
            tool: self.tool.clone(),
            created: None,
            modified: None,
        }
    }
}

impl YamlElement {
    /// Convert to syster Element
    pub fn to_element(&self, id_str: &str) -> Result<Element, ConversionError> {
        let kind = parse_element_kind(&self.kind)?;
        let visibility = self
            .visibility
            .as_ref()
            .map(|s| parse_visibility(s))
            .unwrap_or(Visibility::Public);

        let mut properties = IndexMap::new();
        for (k, v) in &self.properties {
            properties.insert(Arc::from(k.as_str()), v.to_property_value());
        }

        Ok(Element {
            id: ElementId::from(id_str),
            kind,
            name: self.name.as_ref().map(|s| Arc::from(s.as_str())),
            short_name: self.short_name.as_ref().map(|s| Arc::from(s.as_str())),
            qualified_name: self.qualified_name.as_ref().map(|s| Arc::from(s.as_str())),
            owner: self.owner.as_ref().map(|s| ElementId::from(s.as_str())),
            owned_elements: self
                .owned_elements
                .iter()
                .map(|s| ElementId::from(s.as_str()))
                .collect(),
            documentation: self.documentation.as_ref().map(|s| Arc::from(s.as_str())),
            is_abstract: self.is_abstract,
            visibility,
            properties,
        })
    }
}

impl YamlPropertyValue {
    /// Convert to syster PropertyValue
    pub fn to_property_value(&self) -> PropertyValue {
        match self {
            YamlPropertyValue::String(s) => PropertyValue::String(Arc::from(s.as_str())),
            YamlPropertyValue::Integer(i) => PropertyValue::Integer(*i),
            YamlPropertyValue::Real(r) => PropertyValue::Real(*r),
            YamlPropertyValue::Boolean(b) => PropertyValue::Boolean(*b),
            YamlPropertyValue::Reference(s) => PropertyValue::Reference(ElementId::from(s.as_str())),
            YamlPropertyValue::List(items) => {
                PropertyValue::List(items.iter().map(|v| v.to_property_value()).collect())
            }
        }
    }
}

impl YamlRelationship {
    /// Convert to syster Relationship
    pub fn to_relationship(&self) -> Result<Relationship, ConversionError> {
        let kind = parse_relationship_kind(&self.kind)?;

        Ok(Relationship {
            id: ElementId::from(self.id.as_str()),
            kind,
            source: ElementId::from(self.source.as_str()),
            target: ElementId::from(self.target.as_str()),
            owner: self.owner.as_ref().map(|s| ElementId::from(s.as_str())),
        })
    }
}

// ============================================================================
// Helper functions for parsing enum variants from strings
// ============================================================================

fn parse_element_kind(s: &str) -> Result<ElementKind, ConversionError> {
    // Match against known ElementKind variants
    match s {
        // Packages
        "Package" => Ok(ElementKind::Package),
        "LibraryPackage" => Ok(ElementKind::LibraryPackage),
        // KerML Classifiers
        "Class" => Ok(ElementKind::Class),
        "DataType" => Ok(ElementKind::DataType),
        "Structure" => Ok(ElementKind::Structure),
        "Association" => Ok(ElementKind::Association),
        "AssociationStructure" => Ok(ElementKind::AssociationStructure),
        "Interaction" => Ok(ElementKind::Interaction),
        "Behavior" => Ok(ElementKind::Behavior),
        "Function" => Ok(ElementKind::Function),
        "Predicate" => Ok(ElementKind::Predicate),
        // SysML Definitions
        "PartDefinition" => Ok(ElementKind::PartDefinition),
        "ItemDefinition" => Ok(ElementKind::ItemDefinition),
        "ActionDefinition" => Ok(ElementKind::ActionDefinition),
        "PortDefinition" => Ok(ElementKind::PortDefinition),
        "AttributeDefinition" => Ok(ElementKind::AttributeDefinition),
        "ConnectionDefinition" => Ok(ElementKind::ConnectionDefinition),
        "InterfaceDefinition" => Ok(ElementKind::InterfaceDefinition),
        "AllocationDefinition" => Ok(ElementKind::AllocationDefinition),
        "RequirementDefinition" => Ok(ElementKind::RequirementDefinition),
        "ConstraintDefinition" => Ok(ElementKind::ConstraintDefinition),
        "StateDefinition" => Ok(ElementKind::StateDefinition),
        "CalculationDefinition" => Ok(ElementKind::CalculationDefinition),
        "UseCaseDefinition" => Ok(ElementKind::UseCaseDefinition),
        "AnalysisCaseDefinition" => Ok(ElementKind::AnalysisCaseDefinition),
        "ConcernDefinition" => Ok(ElementKind::ConcernDefinition),
        "ViewDefinition" => Ok(ElementKind::ViewDefinition),
        "ViewpointDefinition" => Ok(ElementKind::ViewpointDefinition),
        "RenderingDefinition" => Ok(ElementKind::RenderingDefinition),
        "EnumerationDefinition" => Ok(ElementKind::EnumerationDefinition),
        "MetadataDefinition" => Ok(ElementKind::MetadataDefinition),
        // SysML Usages
        "PartUsage" => Ok(ElementKind::PartUsage),
        "ItemUsage" => Ok(ElementKind::ItemUsage),
        "ActionUsage" => Ok(ElementKind::ActionUsage),
        "PortUsage" => Ok(ElementKind::PortUsage),
        "AttributeUsage" => Ok(ElementKind::AttributeUsage),
        "ConnectionUsage" => Ok(ElementKind::ConnectionUsage),
        "InterfaceUsage" => Ok(ElementKind::InterfaceUsage),
        "AllocationUsage" => Ok(ElementKind::AllocationUsage),
        "RequirementUsage" => Ok(ElementKind::RequirementUsage),
        "ConstraintUsage" => Ok(ElementKind::ConstraintUsage),
        "StateUsage" => Ok(ElementKind::StateUsage),
        "TransitionUsage" => Ok(ElementKind::TransitionUsage),
        "CalculationUsage" => Ok(ElementKind::CalculationUsage),
        "ReferenceUsage" => Ok(ElementKind::ReferenceUsage),
        "OccurrenceUsage" => Ok(ElementKind::OccurrenceUsage),
        "FlowConnectionUsage" => Ok(ElementKind::FlowConnectionUsage),
        "SuccessionFlowConnectionUsage" => Ok(ElementKind::SuccessionFlowConnectionUsage),
        // KerML Features
        "Feature" => Ok(ElementKind::Feature),
        "Step" => Ok(ElementKind::Step),
        "Expression" => Ok(ElementKind::Expression),
        "BooleanExpression" => Ok(ElementKind::BooleanExpression),
        "Invariant" => Ok(ElementKind::Invariant),
        // Relationships as elements
        "Membership" => Ok(ElementKind::Membership),
        "OwningMembership" => Ok(ElementKind::OwningMembership),
        "FeatureMembership" => Ok(ElementKind::FeatureMembership),
        "Import" => Ok(ElementKind::Import),
        "NamespaceImport" => Ok(ElementKind::NamespaceImport),
        "MembershipImport" => Ok(ElementKind::MembershipImport),
        "Specialization" => Ok(ElementKind::Specialization),
        "FeatureTyping" => Ok(ElementKind::FeatureTyping),
        "Subsetting" => Ok(ElementKind::Subsetting),
        "Redefinition" => Ok(ElementKind::Redefinition),
        "Conjugation" => Ok(ElementKind::Conjugation),
        // Metadata
        "Comment" => Ok(ElementKind::Comment),
        "Documentation" => Ok(ElementKind::Documentation),
        "TextualRepresentation" => Ok(ElementKind::TextualRepresentation),
        "MetadataUsage" => Ok(ElementKind::MetadataUsage),
        "AnnotatingElement" => Ok(ElementKind::AnnotatingElement),
        // Other is a unit variant - fallback for unknown types
        "Other" | _ => Ok(ElementKind::Other),
    }
}

fn parse_relationship_kind(s: &str) -> Result<RelationshipKind, ConversionError> {
    match s {
        "Specialization" => Ok(RelationshipKind::Specialization),
        "FeatureTyping" => Ok(RelationshipKind::FeatureTyping),
        "Subsetting" => Ok(RelationshipKind::Subsetting),
        "Redefinition" => Ok(RelationshipKind::Redefinition),
        "Conjugation" => Ok(RelationshipKind::Conjugation),
        "FeatureMembership" => Ok(RelationshipKind::FeatureMembership),
        "OwningMembership" => Ok(RelationshipKind::OwningMembership),
        "Membership" => Ok(RelationshipKind::Membership),
        "NamespaceImport" => Ok(RelationshipKind::NamespaceImport),
        "MembershipImport" => Ok(RelationshipKind::MembershipImport),
        "Dependency" => Ok(RelationshipKind::Dependency),
        "Allocation" => Ok(RelationshipKind::Allocation),
        _ => Err(ConversionError::invalid_structure(format!(
            "Unknown relationship kind: {}",
            s
        ))),
    }
}

fn parse_visibility(s: &str) -> Visibility {
    match s {
        "Public" => Visibility::Public,
        "Private" => Visibility::Private,
        "Protected" => Visibility::Protected,
        _ => Visibility::Public,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_yaml_model_roundtrip() {
        // Create a simple model
        let mut model = Model::default();

        let pkg_id = ElementId::generate();
        let pkg = Element {
            id: pkg_id.clone(),
            kind: ElementKind::Package,
            name: Some(Arc::from("TestPackage")),
            short_name: None,
            qualified_name: Some(Arc::from("TestPackage")),
            owner: None,
            owned_elements: vec![],
            documentation: Some(Arc::from("A test package")),
            is_abstract: false,
            visibility: Visibility::Public,
            properties: IndexMap::new(),
        };

        model.elements.insert(pkg_id.clone(), pkg);
        model.roots.push(pkg_id);

        // Convert to YAML model
        let yaml_model = YamlModel::from(&model);

        // Serialize to YAML string
        let yaml_str = serde_saphyr::to_string(&yaml_model).unwrap();
        println!("YAML output:\n{}", yaml_str);

        // Deserialize back
        let restored_yaml: YamlModel = serde_saphyr::from_str(&yaml_str).unwrap();

        // Convert back to Model
        let restored_model = restored_yaml.to_model().unwrap();

        // Verify
        assert_eq!(model.roots.len(), restored_model.roots.len());
        assert_eq!(model.elements.len(), restored_model.elements.len());
    }
}
