# converters/sysml_to_k8s.py
from pathlib import Path
from typing import Optional
from schemas.sysml import Package, Part
from schemas.k8s import Deployment, Service
from coders.sysml_k8s import PartToDeployment

def convert_sysml_to_k8s(
    input_path: Path,
    output_path: Optional[Path] = None,
    api_version: str = "apps/v1",
    output_format: str = "single"
) -> list[dict]:
    """Convert SysML model to K8s manifests."""
    
    # Parse SysML using syster bridge
    from syster_bridge import parse_sysml
    model = parse_sysml(input_path)
    
    # Convert to Pydantic models
    package = Package.model_validate(model)
    
    # Convert each SysML element to K8s resources
    resources = []
    for member in package.members:
        if isinstance(member, Part):
            coder = PartToDeployment()
            deployment = coder.encode(member)
            resources.append(deployment)
        elif isinstance(member, Connection):
            coder = ConnectionToService()
            service = coder.encode(member)
            resources.append(service)
        # ... more element types
    
    # Output in requested format
    if output_path:
        write_k8s_manifests(resources, output_path, output_format)
    
    return [r.model_dump(by_alias=True, exclude_none=True) for r in resources]
