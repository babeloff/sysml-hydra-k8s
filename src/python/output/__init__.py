# output/__init__.py
from .k8s_writer import write_k8s_manifests, OutputFormat

__all__ = ["write_k8s_manifests", "OutputFormat"]
