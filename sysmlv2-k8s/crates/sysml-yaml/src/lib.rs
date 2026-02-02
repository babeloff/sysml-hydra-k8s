//! SysML-YAML: Bidirectional converter between SysMLv2 and YAML
//!
//! This crate provides tools for serializing SysMLv2 models to YAML format
//! and deserializing YAML back to SysMLv2 model structures. It uses syster's
//! interchange types as the canonical model representation.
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

pub mod converter;
pub mod error;
pub mod yaml_model;

// Re-export main types for convenience
pub use converter::{Converter, ConverterConfig};
pub use error::{ConversionError, Result};
pub use yaml_model::{YamlElement, YamlModel, YamlModelMetadata, YamlPropertyValue, YamlRelationship};

// Re-export syster interchange types for convenience
pub use syster::interchange::{
    Element, ElementId, ElementKind, Model, ModelMetadata, Relationship, RelationshipKind,
};
pub use syster::interchange::model::{PropertyValue, Visibility};
