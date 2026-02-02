# coders/sysml_k8s.py
from hydra.coder import Coder, coder
from schemas.sysml import Part, Element, Multiplicity, Package
from schemas.k8s import Deployment, DeploymentSpec, ObjectMeta, TypeMeta
from typing import TypeVar

T = TypeVar('T')
U = TypeVar('U')

def to_kebab_case(name: str) -> str:
    """Convert name to k8s-compatible kebab-case."""
    import re
    s1 = re.sub('(.)([A-Z][a-z]+)', r'\1-\2', name)
    return re.sub('([a-z0-9])([A-Z])', r'\1-\2', s1).lower()

@coder(Part, Deployment)
class PartToDeployment(Coder[Part, Deployment]):
    """Bidirectional coder: SysML Part ↔ K8s Deployment."""
    
    def encode(self, part: Part) -> Deployment:
        """Convert SysML Part to K8s Deployment."""
        meta = ObjectMeta(
            name=to_kebab_case(part.element.element_name or part.element.element_id),
            namespace=self.package_to_namespace(part.element.element_owner),
            labels={"app": part.element.element_name or part.element.element_id},
            annotations=self.annotations_to_k8s(part.element.annotations)
        )
        
        spec = DeploymentSpec(
            replicas=self.multiplicity_to_replicas(part.multiplicity),
            selector=LabelSelector(
                match_labels={"app": part.element.element_name}
            ),
            template=PodTemplateSpec(
                metadata=meta,
                spec=self.part_to_pod_spec(part)
            )
        )
        
        return Deployment(
            type_meta=TypeMeta(api_version="apps/v1", kind="Deployment"),
            metadata=meta,
            spec=spec,
            status=None
        )
    
    def decode(self, deployment: Deployment) -> Part:
        """Convert K8s Deployment to SysML Part."""
        return Part(
            element=Element(
                element_id=deployment.metadata.uid or deployment.metadata.name,
                element_name=deployment.metadata.name,
                element_owner=self.namespace_to_package_ref(deployment.metadata.namespace),
                annotations=self.k8s_to_annotations(deployment.metadata.annotations)
            ),
            part_type=None,  # Infer from container images
            multiplicity=self.replicas_to_multiplicity(
                deployment.spec.replicas or 1
            ),
            nested_parts=self.containers_to_nested_parts(
                deployment.spec.template.spec
            ),
            ports=self.container_ports_to_sysml_ports(
                deployment.spec.template.spec
            )
        )
    
    def multiplicity_to_replicas(self, mult: Multiplicity) -> int:
        """Convert SysML multiplicity to K8s replicas."""
        if mult.upper is None:
            return 1  # Unbounded defaults to 1
        return mult.upper
    
    def replicas_to_multiplicity(self, replicas: int) -> Multiplicity:
        """Convert K8s replicas to SysML multiplicity."""
        return Multiplicity(lower=replicas, upper=replicas)

# Helper coders
@coder(Multiplicity, int)
class MultiplicityToReplicas(Coder[Multiplicity, int]):
    def encode(self, mult: Multiplicity) -> int:
        return mult.upper if mult.upper else 1
    
    def decode(self, replicas: int) -> Multiplicity:
        return Multiplicity(lower=replicas, upper=replicas)

@coder(Package, str)
class PackageToNamespace(Coder[Package, str]):
    def encode(self, package: Package) -> str:
        return to_kebab_case(package.element.element_name or "default")
    
    def decode(self, namespace: str) -> Package:
        return Package(
            element=Element(element_id=namespace, element_name=namespace),
            members=[],
            imports=[]
        )
