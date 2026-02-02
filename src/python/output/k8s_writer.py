# output/k8s_writer.py
from pathlib import Path
from ruamel.yaml import YAML
from typing import Literal

OutputFormat = Literal["single", "directory", "kustomize", "helm"]

def write_k8s_manifests(
    resources: list,
    output_path: Path,
    format: OutputFormat = "single"
) -> None:
    """Write K8s manifests in specified format."""
    
    yaml = YAML()
    yaml.default_flow_style = False
    
    if format == "single":
        # Single file with document separators
        with output_path.open('w') as f:
            for i, resource in enumerate(resources):
                if i > 0:
                    f.write("---\n")
                yaml.dump(resource, f)
    
    elif format == "directory":
        # Directory structure by namespace/kind
        output_path.mkdir(parents=True, exist_ok=True)
        for resource in resources:
            namespace = resource.get("metadata", {}).get("namespace", "default")
            kind = resource.get("kind", "unknown").lower()
            name = resource.get("metadata", {}).get("name", "unnamed")
            
            ns_dir = output_path / namespace
            ns_dir.mkdir(exist_ok=True)
            
            file_path = ns_dir / f"{kind}-{name}.yaml"
            with file_path.open('w') as f:
                yaml.dump(resource, f)
    
    elif format == "kustomize":
        write_kustomize_layout(resources, output_path)
    
    elif format == "helm":
        write_helm_chart(resources, output_path)
