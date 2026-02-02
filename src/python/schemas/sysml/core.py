# schemas/sysml/core.py
from hydra import types as T
from hydra.dsl import record, union, field, optional, list_of

# Base element with identity and ownership
Element = record("Element", [
    field("element_id", T.string),
    field("element_name", optional(T.string)),
    field("element_owner", optional(T.ref("ElementRef"))),
    field("annotations", list_of(T.ref("Annotation")))
])

# Package as a graph container (maps to λG let-terms)
Package = record("Package", [
    field("element", T.ref("Element")),
    field("members", list_of(T.ref("Member"))),
    field("imports", list_of(T.ref("Import")))
])

# Part definition with multiplicity
Part = record("Part", [
    field("element", T.ref("Element")),
    field("part_type", optional(T.ref("TypeRef"))),
    field("multiplicity", T.ref("Multiplicity")),
    field("nested_parts", list_of(T.ref("Part"))),
    field("ports", list_of(T.ref("Port")))
])

# Multiplicity as bounds
Multiplicity = record("Multiplicity", [
    field("lower", T.int32),
    field("upper", optional(T.int32))  # None means unbounded
])

# Connection as graph edge
Connection = record("Connection", [
    field("element", T.ref("Element")),
    field("ends", list_of(T.ref("ConnectionEnd"))),
    field("connection_type", optional(T.ref("TypeRef")))
])

ConnectionEnd = record("ConnectionEnd", [
    field("role", optional(T.string)),
    field("target", T.ref("ElementRef")),
    field("multiplicity", T.ref("Multiplicity"))
])

# Element reference (λG dependency path concept)
ElementRef = union("ElementRef", [
    ("ref_by_id", T.string),
    ("ref_by_path", list_of(T.string)),  # Qualified name
    ("ref_inline", T.ref("Element"))
])
