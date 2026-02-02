# SysMLv2-K8s Converter

Bidirectional converters between SysMLv2 models and Kubernetes manifests using Hydra's LambdaGraph-based transformation approach.

## Project Structure

```
sysmlv2-k8s/
├── Cargo.toml              # Workspace configuration
├── crates/
│   ├── sysml-yaml/         # SysML ↔ YAML converter (Phase 1)
│   ├── sysml-hydra/        # Hydra schema for SysML (Phase 2)
│   ├── k8s-hydra/          # Hydra schema for K8s (Phase 3)
│   └── sysml-k8s/          # Combined converter (Phase 4)
├── examples/
│   ├── vehicle.sysml       # Example SysMLv2 textual model
│   └── vehicle.yaml        # Example model in YAML format
└── schemas/
    ├── sysml/              # Hydra SysML schemas (future)
    └── k8s/                # Hydra K8s schemas (future)
```

## Phase 1: SysML ↔ YAML Converter

The `sysml-yaml` crate provides bidirectional conversion between SysMLv2 models (using syster's interchange types) and YAML format.

### Key Features

- **SysML v2 text parsing**: Parse `.sysml` and `.kerml` files directly using syster's parser
- **Uses syster interchange types**: Full compatibility with the SysML v2 metamodel (60+ element kinds)
- **Multiple format support**: Convert between SysML text, YAML, XMI, JSON-LD, and KPAR formats
- **Validation**: Check model structure for referential integrity
- **Human-readable YAML**: Clean, documented YAML format for model editing

### Building

```bash
cargo build --release
```

### Usage

**Convert SysML text files to YAML:**
```bash
cargo run --bin sysml2yaml -- input.sysml -o output.yaml
cargo run --bin sysml2yaml -- input.kerml -o output.yaml
```

**Convert interchange formats to YAML:**
```bash
cargo run --bin sysml2yaml -- input.xmi -o output.yaml
cargo run --bin sysml2yaml -- input.jsonld -o output.yaml
cargo run --bin sysml2yaml -- input.kpar -o output.yaml
```

**Convert YAML to interchange formats:**
```bash
cargo run --bin yaml2sysml -- input.yaml -o output.xmi -f xmi
cargo run --bin yaml2sysml -- input.yaml -o output.jsonld -f jsonld
cargo run --bin yaml2sysml -- input.yaml -o output.kpar -f kpar
```

### CLI Options

**sysml2yaml:**
- Supported input formats: `.sysml`, `.kerml`, `.xmi`, `.json`, `.jsonld`, `.kpar`, `.yaml`, `.yml`
- `--validate` - Validate model structure before conversion
- `--strict` - Fail on warnings

**yaml2sysml:**
- `-f, --format <FORMAT>` - Output format: xmi (default), jsonld, kpar
- `--validate` - Validate input before conversion
- `--strict` - Fail on warnings

### Example

Given a SysML v2 text file (`vehicle.sysml`):

```sysml
package VehicleSystem {
    part def Vehicle {
        part engine : Engine[1];
        part transmission : Transmission[1];
        part wheel : Wheel[4];
    }
    
    part def Engine {
        attribute displacement : Real;
        attribute maxPower : Real;
    }
    
    part def Transmission {
        attribute gearCount : Integer;
    }
    
    part def Wheel {
        attribute diameter : Real;
    }
}
```

Convert to YAML:
```bash
cargo run --bin sysml2yaml -- vehicle.sysml -o vehicle.yaml
```

Output (`vehicle.yaml`):
```yaml
roots:
- <uuid>

elements:
  <uuid>:
    kind: Package
    name: VehicleSystem
    qualified_name: VehicleSystem
    owned_elements:
      - <uuid>
      - <uuid>
      - ...

  <uuid>:
    kind: PartDefinition
    name: Vehicle
    qualified_name: VehicleSystem::Vehicle
    owner: <uuid>
    owned_elements:
      - <uuid>
      - <uuid>
      - <uuid>

relationships:
  - id: rel_1
    kind: FeatureTyping
    source: <uuid>
    target: Engine
```

### Library Usage

```rust
use sysml_yaml::{Converter, YamlModel};
use syster::interchange::{Model, Element, ElementKind, ElementId};
use std::sync::Arc;

// Create a model using syster interchange types
let mut model = Model::default();
let pkg_id = ElementId::generate();
let pkg = Element {
    id: pkg_id.clone(),
    kind: ElementKind::Package,
    name: Some(Arc::from("MyPackage")),
    ..Default::default()
};
model.elements.insert(pkg_id.clone(), pkg);
model.roots.push(pkg_id);

// Convert to YAML
let converter = Converter::new();
let yaml = converter.to_yaml(&model).unwrap();

// Convert back to model
let restored = converter.from_yaml(&yaml).unwrap();
```

### Supported Element Types

The converter supports all 60+ SysML v2 element kinds including:

**Packages:** Package, LibraryPackage

**Definitions:** PartDefinition, ItemDefinition, ActionDefinition, PortDefinition, AttributeDefinition, ConnectionDefinition, RequirementDefinition, ConstraintDefinition, StateDefinition, ViewDefinition, etc.

**Usages:** PartUsage, ItemUsage, ActionUsage, PortUsage, AttributeUsage, ConnectionUsage, RequirementUsage, ConstraintUsage, StateUsage, TransitionUsage, etc.

**Relationships:** Specialization, FeatureTyping, Subsetting, Redefinition, Membership, OwningMembership, FeatureMembership, Import, etc.

## Testing

```bash
cargo test
```

## Dependencies

- **syster-base** (git) - SysML v2 parser and interchange types
- **serde/serde_yaml** - Serialization
- **clap** - CLI argument parsing
- **indexmap** - Order-preserving maps

## Future Phases

- **Phase 2**: Implement Hydra schemas for SysML elements
- **Phase 3**: Implement Hydra schemas for Kubernetes resources
- **Phase 4**: Build complete SysML ↔ K8s transformation pipeline
- **Phase 5**: Add validation, optimization, and tooling
- **Phase 6**: Production hardening and ecosystem integration

## License

Apache-2.0
