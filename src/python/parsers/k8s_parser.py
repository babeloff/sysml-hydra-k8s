# parsers/k8s_parser.py
from ruamel.yaml import YAML
from pathlib import Path
from typing import Iterator
from schemas.k8s import Resource

def parse_k8s_manifests(path: Path) -> Iterator[Resource]:
    """Parse K8s manifest file(s), handling multi-document YAML."""
    yaml = YAML()
    
    if path.is_dir():
        for file in path.glob("**/*.yaml"):
            yield from parse_k8s_manifests(file)
    else:
        with path.open() as f:
            for doc in yaml.load_all(f):
                if doc:  # Skip empty documents
                    yield parse_k8s_resource(doc)

def parse_k8s_resource(doc: dict) -> Resource:
    """Parse a single K8s resource document."""
    kind = doc.get("kind")
    api_version = doc.get("apiVersion")
    
    # Route to appropriate parser based on kind
    parser = K8S_PARSERS.get(kind)
    if parser:
        return parser(doc)
    else:
        return GenericResource(doc)
