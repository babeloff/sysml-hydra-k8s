# converters/k8s_to_sysml.py
from pathlib import Path
from typing import Optional
from schemas.sysml import Package, Part
from parsers.k8s_parser import parse_k8s_manifests
from coders.sysml_k8s import PartToDeployment, ConnectionToService

def convert_k8s_to_sysml(
    input_path: Path,
    output_path: Optional[Path] = None,
    merge_existing: bool = False,
    include_trace: bool = False
) -> Package:
    """Convert K8s manifests to SysML model."""
    
    # Parse all K8s resources
    resources = list(parse_k8s_manifests(input_path))
    
    # Group by namespace
    by_namespace = group_by_namespace(resources)
    
    # Create SysML packages for each namespace
    packages = []
    for namespace, resources in by_namespace.items():
        package = Package(
            element=Element(element_id=namespace, element_name=namespace),
            members=[],
            imports=[]
        )
        
        # Convert each resource using appropriate coder
        for resource in resources:
            coder = get_coder_for_kind(resource.type_meta.kind)
            if coder:
                member = coder.decode(resource)
                if include_trace:
                    member = add_traceability(member, resource)
                package.members.append(member)
        
        packages.append(package)
    
    # Create root package
    root = Package(
        element=Element(element_id="root", element_name="K8sModel"),
        members=packages,
        imports=[]
    )
    
    if output_path:
        write_sysml(root, output_path)
    
    return root
