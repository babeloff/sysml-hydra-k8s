# parsers/__init__.py
from .k8s_parser import parse_k8s_manifests, parse_k8s_resource

__all__ = ["parse_k8s_manifests", "parse_k8s_resource"]
