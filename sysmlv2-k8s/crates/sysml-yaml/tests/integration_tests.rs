//! Integration tests for sysml-yaml converter using syster interchange types

use indexmap::IndexMap;
use pretty_assertions::assert_eq;
use std::sync::Arc;
use sysml_yaml::*;

/// Create a simple test model with a package
fn create_simple_model() -> Model {
    let mut model = Model::default();

    let pkg_id = ElementId::from("pkg-001");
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

    model
}

/// Create a complex model with nested elements
fn create_complex_model() -> Model {
    let mut model = Model::default();

    let pkg_id = ElementId::from("pkg-vehicle");
    let part_def_id = ElementId::from("part-engine-def");
    let part_usage_id = ElementId::from("part-engine-usage");
    let port_def_id = ElementId::from("port-fuel-def");
    let req_id = ElementId::from("req-efficiency");

    // Package
    let pkg = Element {
        id: pkg_id.clone(),
        kind: ElementKind::Package,
        name: Some(Arc::from("VehicleSystem")),
        short_name: None,
        qualified_name: Some(Arc::from("VehicleSystem")),
        owner: None,
        owned_elements: vec![
            part_def_id.clone(),
            part_usage_id.clone(),
            port_def_id.clone(),
            req_id.clone(),
        ],
        documentation: Some(Arc::from("Vehicle system model")),
        is_abstract: false,
        visibility: Visibility::Public,
        properties: IndexMap::new(),
    };

    // Part Definition
    let part_def = Element {
        id: part_def_id.clone(),
        kind: ElementKind::PartDefinition,
        name: Some(Arc::from("Engine")),
        short_name: None,
        qualified_name: Some(Arc::from("VehicleSystem::Engine")),
        owner: Some(pkg_id.clone()),
        owned_elements: vec![],
        documentation: Some(Arc::from("Engine component definition")),
        is_abstract: false,
        visibility: Visibility::Public,
        properties: IndexMap::new(),
    };

    // Part Usage
    let mut part_usage_props = IndexMap::new();
    part_usage_props.insert(
        Arc::from("multiplicity_lower"),
        PropertyValue::Integer(1),
    );
    part_usage_props.insert(
        Arc::from("multiplicity_upper"),
        PropertyValue::Integer(2),
    );

    let part_usage = Element {
        id: part_usage_id.clone(),
        kind: ElementKind::PartUsage,
        name: Some(Arc::from("engine")),
        short_name: None,
        qualified_name: Some(Arc::from("VehicleSystem::engine")),
        owner: Some(pkg_id.clone()),
        owned_elements: vec![],
        documentation: None,
        is_abstract: false,
        visibility: Visibility::Public,
        properties: part_usage_props,
    };

    // Port Definition
    let port_def = Element {
        id: port_def_id.clone(),
        kind: ElementKind::PortDefinition,
        name: Some(Arc::from("FuelPort")),
        short_name: None,
        qualified_name: Some(Arc::from("VehicleSystem::FuelPort")),
        owner: Some(pkg_id.clone()),
        owned_elements: vec![],
        documentation: None,
        is_abstract: false,
        visibility: Visibility::Public,
        properties: IndexMap::new(),
    };

    // Requirement
    let mut req_props = IndexMap::new();
    req_props.insert(
        Arc::from("text"),
        PropertyValue::String(Arc::from("The vehicle shall achieve at least 30 mpg")),
    );

    let req = Element {
        id: req_id.clone(),
        kind: ElementKind::RequirementDefinition,
        name: Some(Arc::from("FuelEfficiency")),
        short_name: Some(Arc::from("REQ-001")),
        qualified_name: Some(Arc::from("VehicleSystem::FuelEfficiency")),
        owner: Some(pkg_id.clone()),
        owned_elements: vec![],
        documentation: None,
        is_abstract: false,
        visibility: Visibility::Public,
        properties: req_props,
    };

    model.elements.insert(pkg_id.clone(), pkg);
    model.elements.insert(part_def_id, part_def);
    model.elements.insert(part_usage_id, part_usage);
    model.elements.insert(port_def_id, port_def);
    model.elements.insert(req_id, req);
    model.roots.push(pkg_id);

    // Add a specialization relationship
    let spec_rel = Relationship {
        id: ElementId::from("rel-spec-001"),
        kind: RelationshipKind::Specialization,
        source: ElementId::from("part-engine-usage"),
        target: ElementId::from("part-engine-def"),
        owner: Some(ElementId::from("pkg-vehicle")),
    };
    model.relationships.push(spec_rel);

    model
}

/// Test basic YAML roundtrip with empty model
#[test]
fn test_yaml_roundtrip_empty() {
    let converter = Converter::new();
    let model = Model::default();

    let yaml = converter.to_yaml(&model).unwrap();
    let restored = converter.from_yaml(&yaml).unwrap();

    assert_eq!(model.elements.len(), restored.elements.len());
    assert_eq!(model.roots.len(), restored.roots.len());
}

/// Test YAML roundtrip with simple package
#[test]
fn test_yaml_roundtrip_simple() {
    let converter = Converter::new();
    let model = create_simple_model();

    let yaml = converter.to_yaml(&model).unwrap();
    println!("Simple model YAML:\n{}", yaml);

    let restored = converter.from_yaml(&yaml).unwrap();

    assert_eq!(model.elements.len(), restored.elements.len());
    assert_eq!(model.roots.len(), restored.roots.len());

    // Check package properties preserved
    let orig_pkg = model.elements.values().next().unwrap();
    let rest_pkg = restored.elements.values().next().unwrap();
    assert_eq!(orig_pkg.name, rest_pkg.name);
    assert_eq!(orig_pkg.documentation, rest_pkg.documentation);
}

/// Test YAML roundtrip with complex model
#[test]
fn test_yaml_roundtrip_complex() {
    let converter = Converter::new();
    let model = create_complex_model();

    let yaml = converter.to_yaml(&model).unwrap();
    println!("Complex model YAML:\n{}", yaml);

    let restored = converter.from_yaml(&yaml).unwrap();

    assert_eq!(model.elements.len(), restored.elements.len());
    assert_eq!(model.roots.len(), restored.roots.len());
    assert_eq!(model.relationships.len(), restored.relationships.len());
}

/// Test that all element kinds are preserved
#[test]
fn test_element_kinds_preserved() {
    let converter = Converter::new();
    let model = create_complex_model();

    let yaml = converter.to_yaml(&model).unwrap();
    let restored = converter.from_yaml(&yaml).unwrap();

    for (id, orig_elem) in &model.elements {
        let rest_elem = restored.elements.get(id).expect("Element should exist");
        assert_eq!(
            format!("{:?}", orig_elem.kind),
            format!("{:?}", rest_elem.kind),
            "Element kind mismatch for {}",
            id.as_str()
        );
    }
}

/// Test property value types are preserved
#[test]
fn test_property_values_preserved() {
    let mut model = Model::default();

    let mut props = IndexMap::new();
    props.insert(Arc::from("string_val"), PropertyValue::String(Arc::from("hello")));
    props.insert(Arc::from("int_val"), PropertyValue::Integer(42));
    props.insert(Arc::from("real_val"), PropertyValue::Real(3.14));
    props.insert(Arc::from("bool_val"), PropertyValue::Boolean(true));
    props.insert(
        Arc::from("list_val"),
        PropertyValue::List(vec![
            PropertyValue::Integer(1),
            PropertyValue::Integer(2),
            PropertyValue::Integer(3),
        ]),
    );

    let elem_id = ElementId::from("elem-props");
    let elem = Element {
        id: elem_id.clone(),
        kind: ElementKind::Package,
        name: Some(Arc::from("PropsTest")),
        short_name: None,
        qualified_name: None,
        owner: None,
        owned_elements: vec![],
        documentation: None,
        is_abstract: false,
        visibility: Visibility::Public,
        properties: props,
    };

    model.elements.insert(elem_id.clone(), elem);
    model.roots.push(elem_id);

    let converter = Converter::new();
    let yaml = converter.to_yaml(&model).unwrap();
    println!("Properties YAML:\n{}", yaml);

    let restored = converter.from_yaml(&yaml).unwrap();
    let rest_elem = restored.elements.values().next().unwrap();

    assert_eq!(rest_elem.properties.len(), 5);
}

/// Test validation catches missing root element
#[test]
fn test_validation_missing_root() {
    let mut model = Model::default();
    model.roots.push(ElementId::from("nonexistent"));

    let converter = Converter::with_config(ConverterConfig::new().validate(true));
    let result = converter.to_yaml(&model);

    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.to_string().contains("not found"));
}

/// Test validation catches invalid owner reference
#[test]
fn test_validation_invalid_owner() {
    let mut model = Model::default();

    let elem_id = ElementId::from("elem-001");
    let elem = Element {
        id: elem_id.clone(),
        kind: ElementKind::Package,
        name: Some(Arc::from("Test")),
        short_name: None,
        qualified_name: None,
        owner: Some(ElementId::from("nonexistent-owner")),
        owned_elements: vec![],
        documentation: None,
        is_abstract: false,
        visibility: Visibility::Public,
        properties: IndexMap::new(),
    };

    model.elements.insert(elem_id.clone(), elem);
    model.roots.push(elem_id);

    let converter = Converter::with_config(ConverterConfig::new().validate(true));
    let result = converter.to_yaml(&model);

    assert!(result.is_err());
}

/// Test validation can be disabled
#[test]
fn test_validation_disabled() {
    let mut model = Model::default();
    model.roots.push(ElementId::from("nonexistent"));

    let converter = Converter::with_config(ConverterConfig::new().validate(false));
    let result = converter.to_yaml(&model);

    // Should succeed with validation disabled
    assert!(result.is_ok());
}

/// Test relationships are preserved
#[test]
fn test_relationships_preserved() {
    let model = create_complex_model();

    let converter = Converter::new();
    let yaml = converter.to_yaml(&model).unwrap();
    let restored = converter.from_yaml(&yaml).unwrap();

    assert_eq!(model.relationships.len(), restored.relationships.len());

    for (orig, rest) in model.relationships.iter().zip(restored.relationships.iter()) {
        assert_eq!(orig.source.as_str(), rest.source.as_str());
        assert_eq!(orig.target.as_str(), rest.target.as_str());
        assert_eq!(format!("{:?}", orig.kind), format!("{:?}", rest.kind));
    }
}

/// Test YamlModel can be serialized and deserialized independently
#[test]
fn test_yaml_model_serde() {
    let model = create_simple_model();
    let yaml_model = YamlModel::from(&model);

    // Serialize to string
    let yaml_str = serde_saphyr::to_string(&yaml_model).unwrap();

    // Deserialize back
    let restored: YamlModel = serde_saphyr::from_str(&yaml_str).unwrap();

    assert_eq!(yaml_model.elements.len(), restored.elements.len());
    assert_eq!(yaml_model.roots.len(), restored.roots.len());
}
