//! YAML-friendly representations of SysML AST types
//!
//! This module provides serde-serializable types that convert from
//! syster's normalized AST elements, preserving source location information.

use serde::{Deserialize, Serialize};
use syster::syntax::normalized::{
    NormalizedDefKind, NormalizedElement, NormalizedRelKind, NormalizedUsageKind,
};

/// YAML-serializable span (source location)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct YamlSpan {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
}

/// Root container for YAML AST output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlAst {
    /// File extension (sysml or kerml)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_type: Option<String>,
    /// Root elements
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elements: Vec<YamlAstElement>,
}

/// YAML-serializable AST element (union of all element types)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum YamlAstElement {
    Package(YamlPackage),
    Definition(YamlDefinition),
    Usage(YamlUsage),
    Import(YamlImport),
    Alias(YamlAlias),
    Comment(YamlComment),
    Dependency(YamlDependency),
    Filter(YamlFilter),
    Expose(YamlExpose),
}

/// YAML-serializable package
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlPackage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<YamlSpan>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<YamlAstElement>,
}

/// YAML-serializable definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlDefinition {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<YamlSpan>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name_span: Option<YamlSpan>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relationships: Vec<YamlRelationshipAst>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<YamlAstElement>,
}

/// YAML-serializable usage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlUsage {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<YamlSpan>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name_span: Option<YamlSpan>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relationships: Vec<YamlRelationshipAst>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<YamlAstElement>,
}

/// YAML-serializable relationship
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlRelationshipAst {
    pub kind: String,
    pub target: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_chain: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<YamlSpan>,
}

/// YAML-serializable import
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlImport {
    pub path: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_public: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filters: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<YamlSpan>,
}

/// YAML-serializable alias
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlAlias {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    pub target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_span: Option<YamlSpan>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<YamlSpan>,
}

/// YAML-serializable comment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlComment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    pub content: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub about: Vec<YamlRelationshipAst>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<YamlSpan>,
}

/// YAML-serializable dependency
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlDependency {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<YamlRelationshipAst>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<YamlRelationshipAst>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<YamlSpan>,
}

/// YAML-serializable filter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlFilter {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub metadata_refs: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<YamlSpan>,
}

/// YAML-serializable expose
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlExpose {
    pub import_path: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_recursive: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<YamlSpan>,
}

// ============================================================================
// Conversion from syster normalized types
// ============================================================================

impl YamlSpan {
    pub fn from_syster(span: &syster::base::Span) -> Self {
        YamlSpan {
            start_line: span.start.line,
            start_col: span.start.column,
            end_line: span.end.line,
            end_col: span.end.column,
        }
    }
}

impl<'a> From<&NormalizedElement<'a>> for YamlAstElement {
    fn from(elem: &NormalizedElement<'a>) -> Self {
        match elem {
            NormalizedElement::Package(pkg) => YamlAstElement::Package(YamlPackage::from(pkg)),
            NormalizedElement::Definition(def) => {
                YamlAstElement::Definition(YamlDefinition::from(def))
            }
            NormalizedElement::Usage(usage) => YamlAstElement::Usage(YamlUsage::from(usage)),
            NormalizedElement::Import(imp) => YamlAstElement::Import(YamlImport::from(imp)),
            NormalizedElement::Alias(alias) => YamlAstElement::Alias(YamlAlias::from(alias)),
            NormalizedElement::Comment(comment) => {
                YamlAstElement::Comment(YamlComment::from(comment))
            }
            NormalizedElement::Dependency(dep) => {
                YamlAstElement::Dependency(YamlDependency::from(dep))
            }
            NormalizedElement::Filter(filter) => YamlAstElement::Filter(YamlFilter::from(filter)),
            NormalizedElement::Expose(expose) => YamlAstElement::Expose(YamlExpose::from(expose)),
        }
    }
}

impl<'a> From<&syster::syntax::normalized::NormalizedPackage<'a>> for YamlPackage {
    fn from(pkg: &syster::syntax::normalized::NormalizedPackage<'a>) -> Self {
        YamlPackage {
            name: pkg.name.map(|s| s.to_string()),
            short_name: pkg.short_name.map(|s| s.to_string()),
            span: pkg.span.as_ref().map(YamlSpan::from_syster),
            children: pkg.children.iter().map(YamlAstElement::from).collect(),
        }
    }
}

impl<'a> From<&syster::syntax::normalized::NormalizedDefinition<'a>> for YamlDefinition {
    fn from(def: &syster::syntax::normalized::NormalizedDefinition<'a>) -> Self {
        YamlDefinition {
            kind: def_kind_to_string(&def.kind),
            name: def.name.map(|s| s.to_string()),
            short_name: def.short_name.map(|s| s.to_string()),
            span: def.span.as_ref().map(YamlSpan::from_syster),
            short_name_span: def.short_name_span.as_ref().map(YamlSpan::from_syster),
            doc: def.doc.map(|s| s.to_string()),
            relationships: def
                .relationships
                .iter()
                .map(YamlRelationshipAst::from)
                .collect(),
            children: def.children.iter().map(YamlAstElement::from).collect(),
        }
    }
}

impl<'a> From<&syster::syntax::normalized::NormalizedUsage<'a>> for YamlUsage {
    fn from(usage: &syster::syntax::normalized::NormalizedUsage<'a>) -> Self {
        YamlUsage {
            kind: usage_kind_to_string(&usage.kind),
            name: usage.name.map(|s| s.to_string()),
            short_name: usage.short_name.map(|s| s.to_string()),
            span: usage.span.as_ref().map(YamlSpan::from_syster),
            short_name_span: usage.short_name_span.as_ref().map(YamlSpan::from_syster),
            doc: usage.doc.map(|s| s.to_string()),
            relationships: usage
                .relationships
                .iter()
                .map(YamlRelationshipAst::from)
                .collect(),
            children: usage.children.iter().map(YamlAstElement::from).collect(),
        }
    }
}

impl<'a> From<&syster::syntax::normalized::NormalizedRelationship<'a>> for YamlRelationshipAst {
    fn from(rel: &syster::syntax::normalized::NormalizedRelationship<'a>) -> Self {
        YamlRelationshipAst {
            kind: rel_kind_to_string(&rel.kind),
            target: rel.target.as_str().to_string(),
            is_chain: rel.target.is_chain(),
            span: rel.span.as_ref().map(YamlSpan::from_syster),
        }
    }
}

impl<'a> From<&syster::syntax::normalized::NormalizedImport<'a>> for YamlImport {
    fn from(imp: &syster::syntax::normalized::NormalizedImport<'a>) -> Self {
        YamlImport {
            path: imp.path.to_string(),
            is_public: imp.is_public,
            filters: imp.filters.clone(),
            span: imp.span.as_ref().map(YamlSpan::from_syster),
        }
    }
}

impl<'a> From<&syster::syntax::normalized::NormalizedAlias<'a>> for YamlAlias {
    fn from(alias: &syster::syntax::normalized::NormalizedAlias<'a>) -> Self {
        YamlAlias {
            name: alias.name.map(|s| s.to_string()),
            short_name: alias.short_name.map(|s| s.to_string()),
            target: alias.target.to_string(),
            target_span: alias.target_span.as_ref().map(YamlSpan::from_syster),
            span: alias.span.as_ref().map(YamlSpan::from_syster),
        }
    }
}

impl<'a> From<&syster::syntax::normalized::NormalizedComment<'a>> for YamlComment {
    fn from(comment: &syster::syntax::normalized::NormalizedComment<'a>) -> Self {
        YamlComment {
            name: comment.name.map(|s| s.to_string()),
            short_name: comment.short_name.map(|s| s.to_string()),
            content: comment.content.to_string(),
            about: comment.about.iter().map(YamlRelationshipAst::from).collect(),
            span: comment.span.as_ref().map(YamlSpan::from_syster),
        }
    }
}

impl<'a> From<&syster::syntax::normalized::NormalizedDependency<'a>> for YamlDependency {
    fn from(dep: &syster::syntax::normalized::NormalizedDependency<'a>) -> Self {
        YamlDependency {
            name: dep.name.map(|s| s.to_string()),
            short_name: dep.short_name.map(|s| s.to_string()),
            sources: dep.sources.iter().map(YamlRelationshipAst::from).collect(),
            targets: dep.targets.iter().map(YamlRelationshipAst::from).collect(),
            span: dep.span.as_ref().map(YamlSpan::from_syster),
        }
    }
}

impl<'a> From<&syster::syntax::normalized::NormalizedFilter<'a>> for YamlFilter {
    fn from(filter: &syster::syntax::normalized::NormalizedFilter<'a>) -> Self {
        YamlFilter {
            metadata_refs: filter.metadata_refs.iter().map(|s| s.to_string()).collect(),
            span: filter.span.as_ref().map(YamlSpan::from_syster),
        }
    }
}

impl<'a> From<&syster::syntax::normalized::NormalizedExpose<'a>> for YamlExpose {
    fn from(expose: &syster::syntax::normalized::NormalizedExpose<'a>) -> Self {
        YamlExpose {
            import_path: expose.import_path.to_string(),
            is_recursive: expose.is_recursive,
            span: expose.span.as_ref().map(YamlSpan::from_syster),
        }
    }
}

// ============================================================================
// Helper functions for enum to string conversion
// ============================================================================

fn def_kind_to_string(kind: &NormalizedDefKind) -> String {
    match kind {
        NormalizedDefKind::Part => "PartDefinition",
        NormalizedDefKind::Item => "ItemDefinition",
        NormalizedDefKind::Action => "ActionDefinition",
        NormalizedDefKind::Port => "PortDefinition",
        NormalizedDefKind::Attribute => "AttributeDefinition",
        NormalizedDefKind::Connection => "ConnectionDefinition",
        NormalizedDefKind::Interface => "InterfaceDefinition",
        NormalizedDefKind::Allocation => "AllocationDefinition",
        NormalizedDefKind::Requirement => "RequirementDefinition",
        NormalizedDefKind::Constraint => "ConstraintDefinition",
        NormalizedDefKind::State => "StateDefinition",
        NormalizedDefKind::Calculation => "CalculationDefinition",
        NormalizedDefKind::UseCase => "UseCaseDefinition",
        NormalizedDefKind::AnalysisCase => "AnalysisCaseDefinition",
        NormalizedDefKind::Concern => "ConcernDefinition",
        NormalizedDefKind::View => "ViewDefinition",
        NormalizedDefKind::Viewpoint => "ViewpointDefinition",
        NormalizedDefKind::Rendering => "RenderingDefinition",
        NormalizedDefKind::Enumeration => "EnumerationDefinition",
        NormalizedDefKind::DataType => "DataType",
        NormalizedDefKind::Class => "Class",
        NormalizedDefKind::Structure => "Structure",
        NormalizedDefKind::Behavior => "Behavior",
        NormalizedDefKind::Function => "Function",
        NormalizedDefKind::Association => "Association",
        NormalizedDefKind::Metaclass => "Metaclass",
        NormalizedDefKind::Interaction => "Interaction",
        NormalizedDefKind::Other => "Other",
    }
    .to_string()
}

fn usage_kind_to_string(kind: &NormalizedUsageKind) -> String {
    match kind {
        NormalizedUsageKind::Part => "PartUsage",
        NormalizedUsageKind::Item => "ItemUsage",
        NormalizedUsageKind::Action => "ActionUsage",
        NormalizedUsageKind::Port => "PortUsage",
        NormalizedUsageKind::Attribute => "AttributeUsage",
        NormalizedUsageKind::Connection => "ConnectionUsage",
        NormalizedUsageKind::Interface => "InterfaceUsage",
        NormalizedUsageKind::Allocation => "AllocationUsage",
        NormalizedUsageKind::Requirement => "RequirementUsage",
        NormalizedUsageKind::Constraint => "ConstraintUsage",
        NormalizedUsageKind::State => "StateUsage",
        NormalizedUsageKind::Calculation => "CalculationUsage",
        NormalizedUsageKind::Reference => "ReferenceUsage",
        NormalizedUsageKind::Occurrence => "OccurrenceUsage",
        NormalizedUsageKind::Flow => "FlowConnectionUsage",
        NormalizedUsageKind::View => "ViewUsage",
        NormalizedUsageKind::Viewpoint => "ViewpointUsage",
        NormalizedUsageKind::Rendering => "RenderingUsage",
        NormalizedUsageKind::Feature => "Feature",
        NormalizedUsageKind::Other => "Other",
    }
    .to_string()
}

fn rel_kind_to_string(kind: &NormalizedRelKind) -> String {
    match kind {
        NormalizedRelKind::Specializes => "Specializes",
        NormalizedRelKind::Redefines => "Redefines",
        NormalizedRelKind::Subsets => "Subsets",
        NormalizedRelKind::TypedBy => "TypedBy",
        NormalizedRelKind::References => "References",
        NormalizedRelKind::Performs => "Performs",
        NormalizedRelKind::Satisfies => "Satisfies",
        NormalizedRelKind::Exhibits => "Exhibits",
        NormalizedRelKind::Includes => "Includes",
        NormalizedRelKind::Asserts => "Asserts",
        NormalizedRelKind::Verifies => "Verifies",
        NormalizedRelKind::Meta => "Meta",
        NormalizedRelKind::Crosses => "Crosses",
        NormalizedRelKind::Expression => "Expression",
        NormalizedRelKind::About => "About",
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_yaml_span_serialization() {
        let span = YamlSpan {
            start_line: 10,
            start_col: 5,
            end_line: 10,
            end_col: 20,
        };
        let yaml = serde_saphyr::to_string(&span).unwrap();
        assert!(yaml.contains("start_line: 10"));
        assert!(yaml.contains("start_col: 5"));
    }

    #[test]
    fn test_yaml_package_serialization() {
        let pkg = YamlPackage {
            name: Some("TestPackage".to_string()),
            short_name: None,
            span: Some(YamlSpan {
                start_line: 1,
                start_col: 0,
                end_line: 10,
                end_col: 1,
            }),
            children: vec![],
        };
        let yaml = serde_saphyr::to_string(&pkg).unwrap();
        assert!(yaml.contains("TestPackage"));
    }
}
