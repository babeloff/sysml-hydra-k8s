//! SysML-YAML: Bidirectional converter between SysMLv2 and YAML
//!
//! This crate provides tools for serializing SysMLv2 models to YAML format
//! and deserializing YAML back to SysMLv2 model structures.
//!
//! Two conversion approaches are available:
//!
//! 1. **Interchange Model-based** (`Converter`): Uses syster's interchange types
//!    (Model, Element) for a semantic, graph-based representation. Best for
//!    interoperability with other tools and formats (XMI, JSON-LD).
//!
//! 2. **AST-based** (`AstConverter`): Uses syster's normalized AST types,
//!    preserving source locations and syntactic structure. Best for
//!    round-tripping and tooling that needs source fidelity.
//!
//! # Example
//!
//! ```rust,ignore
//! use sysml_yaml::Converter;
//! use syster::interchange::{Model, Element, ElementKind, ElementId};
//! use std::sync::Arc;
//!
//! // Create a model using syster types
//! let mut model = Model::default();
//! let pkg_id = ElementId::generate();
//! let pkg = Element {
//!     id: pkg_id.clone(),
//!     kind: ElementKind::Package,
//!     name: Some(Arc::from("MyPackage")),
//!     ..Default::default()
//! };
//! model.elements.insert(pkg_id.clone(), pkg);
//! model.roots.push(pkg_id);
//!
//! // Convert to YAML
//! let converter = Converter::new();
//! let yaml = converter.to_yaml(&model).unwrap();
//! println!("{}", yaml);
//!
//! // Convert back to model
//! let restored = converter.from_yaml(&yaml).unwrap();
//! ```

pub mod ast_converter;
pub mod converter;
pub mod error;
pub mod yaml_ast;
pub mod yaml_model;

// Re-export main types for convenience
pub use converter::{Converter, ConverterConfig};
pub use ast_converter::{AstConverter, AstConverterConfig};
pub use error::{ConversionError, Result};
pub use yaml_model::{YamlElement, YamlModel, YamlModelMetadata, YamlPropertyValue, YamlRelationship};
pub use yaml_ast::{YamlAst, YamlAstElement, YamlPackage, YamlDefinition, YamlUsage, YamlSpan};

// Re-export syster interchange types for convenience
pub use syster::interchange::{
    Element, ElementId, ElementKind, Model, ModelMetadata, Relationship, RelationshipKind,
};
pub use syster::interchange::model::{PropertyValue, Visibility};
