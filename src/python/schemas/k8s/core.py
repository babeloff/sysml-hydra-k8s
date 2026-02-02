# schemas/k8s/core.py
from hydra import types as T
from hydra.dsl import record, union, field, optional, list_of, map_of

# TypeMeta identifies the resource kind
TypeMeta = record("TypeMeta", [
    field("api_version", T.string),
    field("kind", T.string)
])

# ObjectMeta provides identity
ObjectMeta = record("ObjectMeta", [
    field("name", T.string),
    field("namespace", optional(T.string)),
    field("labels", map_of(T.string, T.string)),
    field("annotations", map_of(T.string, T.string)),
    field("uid", optional(T.string)),
    field("resource_version", optional(T.string))
])

# Condition status enum
ConditionStatus = union("ConditionStatus", [
    ("true", T.unit),
    ("false", T.unit),
    ("unknown", T.unit)
])

# Status condition
Condition = record("Condition", [
    field("type", T.string),
    field("status", T.ref("ConditionStatus")),
    field("reason", optional(T.string)),
    field("message", optional(T.string)),
    field("last_transition_time", optional(T.string))
])

# Generic status
Status = record("Status", [
    field("conditions", list_of(T.ref("Condition"))),
    field("observed_generation", optional(T.int64))
])

# Generic resource wrapper (parameterized)
def Resource(spec_type: str) -> T.Type:
    return record(f"Resource_{spec_type}", [
        field("type_meta", T.ref("TypeMeta")),
        field("metadata", T.ref("ObjectMeta")),
        field("spec", T.ref(spec_type)),
        field("status", optional(T.ref("Status")))
    ])
