# schemas/sysml/__init__.py
from .core import (
    Element,
    Package,
    Part,
    Multiplicity,
    Connection,
    ConnectionEnd,
    ElementRef,
)
from .constraints import (
    package_member_count,
    element_name_pattern,
    multiplicity_bounds,
    ownership_transitivity,
)

__all__ = [
    "Element",
    "Package",
    "Part",
    "Multiplicity",
    "Connection",
    "ConnectionEnd",
    "ElementRef",
    "package_member_count",
    "element_name_pattern",
    "multiplicity_bounds",
    "ownership_transitivity",
]
