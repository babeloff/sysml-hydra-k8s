//! YAML serialization and deserialization for SysML models
//!
//! This module provides conversion between syster's interchange Model
//! and YAML format using the YamlModel wrapper types.

use crate::error::{ConversionError, Result};
use crate::yaml_model::YamlModel;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use syster::interchange::Model;

/// Configuration options for YAML conversion
#[derive(Debug, Clone)]
pub struct ConverterConfig {
    /// Use pretty-printed output with indentation
    pub pretty: bool,
    /// Validate model structure during conversion
    pub validate: bool,
    /// Strict mode - fail on warnings
    pub strict: bool,
}

impl Default for ConverterConfig {
    fn default() -> Self {
        Self {
            pretty: true,
            validate: true,
            strict: false,
        }
    }
}

impl ConverterConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pretty(mut self, pretty: bool) -> Self {
        self.pretty = pretty;
        self
    }

    pub fn validate(mut self, validate: bool) -> Self {
        self.validate = validate;
        self
    }

    pub fn strict(mut self, strict: bool) -> Self {
        self.strict = strict;
        self
    }
}

/// Converter for SysML Model ↔ YAML transformations
pub struct Converter {
    config: ConverterConfig,
}

impl Converter {
    /// Create a new converter with default configuration
    pub fn new() -> Self {
        Self {
            config: ConverterConfig::default(),
        }
    }

    /// Create a converter with custom configuration
    pub fn with_config(config: ConverterConfig) -> Self {
        Self { config }
    }

    /// Serialize a syster Model to YAML string
    pub fn to_yaml(&self, model: &Model) -> Result<String> {
        if self.config.validate {
            self.validate_model(model)?;
        }

        // Convert to YAML-friendly representation
        let yaml_model = YamlModel::from(model);

        // Serialize to YAML
        let yaml = serde_saphyr::to_string(&yaml_model)?;
        Ok(yaml)
    }

    /// Deserialize a syster Model from YAML string
    pub fn from_yaml(&self, yaml: &str) -> Result<Model> {
        // Parse YAML into our wrapper type
        let yaml_model: YamlModel = serde_saphyr::from_str(yaml)?;

        // Convert to syster Model using our conversion method
        let model = yaml_model.to_model()?;

        if self.config.validate {
            self.validate_model(&model)?;
        }

        Ok(model)
    }

    /// Read a Model from a YAML file
    pub fn read_yaml_file(&self, path: impl AsRef<Path>) -> Result<Model> {
        let content = fs::read_to_string(path)?;
        self.from_yaml(&content)
    }

    /// Write a Model to a YAML file
    pub fn write_yaml_file(&self, model: &Model, path: impl AsRef<Path>) -> Result<()> {
        let yaml = self.to_yaml(model)?;
        fs::write(path, yaml)?;
        Ok(())
    }

    /// Read a Model from any reader
    pub fn read_yaml<R: Read>(&self, mut reader: R) -> Result<Model> {
        let mut content = String::new();
        reader.read_to_string(&mut content)?;
        self.from_yaml(&content)
    }

    /// Write a Model to any writer
    pub fn write_yaml<W: Write>(&self, model: &Model, mut writer: W) -> Result<()> {
        let yaml = self.to_yaml(model)?;
        writer.write_all(yaml.as_bytes())?;
        Ok(())
    }

    /// Validate model structure
    fn validate_model(&self, model: &Model) -> Result<()> {
        // Check that root elements exist in the model
        for root_id in &model.roots {
            if !model.elements.contains_key(root_id) {
                return Err(ConversionError::validation(format!(
                    "Root element '{}' not found in model elements",
                    root_id.as_str()
                )));
            }
        }

        // Check that owner references are valid
        for (id, element) in &model.elements {
            if let Some(ref owner_id) = element.owner {
                if !model.elements.contains_key(owner_id) {
                    return Err(ConversionError::validation(format!(
                        "Element '{}' references non-existent owner '{}'",
                        id.as_str(),
                        owner_id.as_str()
                    )));
                }
            }

            // Check owned_elements references
            for owned_id in &element.owned_elements {
                if !model.elements.contains_key(owned_id) {
                    return Err(ConversionError::validation(format!(
                        "Element '{}' references non-existent owned element '{}'",
                        id.as_str(),
                        owned_id.as_str()
                    )));
                }
            }
        }

        // Check relationship references
        for rel in &model.relationships {
            if !model.elements.contains_key(&rel.source) {
                return Err(ConversionError::validation(format!(
                    "Relationship '{}' references non-existent source '{}'",
                    rel.id.as_str(),
                    rel.source.as_str()
                )));
            }
            if !model.elements.contains_key(&rel.target) {
                return Err(ConversionError::validation(format!(
                    "Relationship '{}' references non-existent target '{}'",
                    rel.id.as_str(),
                    rel.target.as_str()
                )));
            }
        }

        Ok(())
    }
}

impl Default for Converter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use indexmap::IndexMap;
    use std::sync::Arc;
    use syster::interchange::{Element, ElementId, ElementKind};
    use syster::interchange::model::Visibility;

    fn create_test_model() -> Model {
        let mut model = Model::default();

        let pkg_id = ElementId::from("pkg-001");
        let part_id = ElementId::from("part-001");

        let pkg = Element {
            id: pkg_id.clone(),
            kind: ElementKind::Package,
            name: Some(Arc::from("TestPackage")),
            short_name: None,
            qualified_name: Some(Arc::from("TestPackage")),
            owner: None,
            owned_elements: vec![part_id.clone()],
            documentation: Some(Arc::from("A test package")),
            is_abstract: false,
            visibility: Visibility::Public,
            properties: IndexMap::new(),
        };

        let part = Element {
            id: part_id.clone(),
            kind: ElementKind::PartDefinition,
            name: Some(Arc::from("Engine")),
            short_name: None,
            qualified_name: Some(Arc::from("TestPackage::Engine")),
            owner: Some(pkg_id.clone()),
            owned_elements: vec![],
            documentation: None,
            is_abstract: false,
            visibility: Visibility::Public,
            properties: IndexMap::new(),
        };

        model.elements.insert(pkg_id.clone(), pkg);
        model.elements.insert(part_id, part);
        model.roots.push(pkg_id);

        model
    }

    #[test]
    fn test_roundtrip_empty_model() {
        let converter = Converter::new();
        let model = Model::default();

        let yaml = converter.to_yaml(&model).unwrap();
        let restored = converter.from_yaml(&yaml).unwrap();

        assert_eq!(model.elements.len(), restored.elements.len());
        assert_eq!(model.roots.len(), restored.roots.len());
    }

    #[test]
    fn test_roundtrip_with_package() {
        let converter = Converter::new();
        let model = create_test_model();

        let yaml = converter.to_yaml(&model).unwrap();
        println!("YAML:\n{}", yaml);

        let restored = converter.from_yaml(&yaml).unwrap();

        assert_eq!(model.elements.len(), restored.elements.len());
        assert_eq!(model.roots.len(), restored.roots.len());
    }

    #[test]
    fn test_validation_missing_root() {
        let converter = Converter::new();

        let mut model = Model::default();
        model.roots.push(ElementId::from("nonexistent"));

        let result = converter.to_yaml(&model);
        assert!(result.is_err());
    }
}
