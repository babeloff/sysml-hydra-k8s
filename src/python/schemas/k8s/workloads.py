# schemas/k8s/workloads.py
from hydra import types as T
from hydra.dsl import record, union, field, optional, list_of, map_of

# Container specification
Container = record("Container", [
    field("name", T.string),
    field("image", T.string),
    field("ports", list_of(T.ref("ContainerPort"))),
    field("env", list_of(T.ref("EnvVar"))),
    field("resources", optional(T.ref("ResourceRequirements"))),
    field("command", list_of(T.string)),
    field("args", list_of(T.string))
])

ContainerPort = record("ContainerPort", [
    field("name", optional(T.string)),
    field("container_port", T.int32),
    field("protocol", optional(T.string))  # TCP, UDP
])

# Pod specification
PodSpec = record("PodSpec", [
    field("containers", list_of(T.ref("Container"))),
    field("init_containers", list_of(T.ref("Container"))),
    field("volumes", list_of(T.ref("Volume"))),
    field("restart_policy", optional(T.string))
])

# Deployment specification
DeploymentSpec = record("DeploymentSpec", [
    field("replicas", optional(T.int32)),
    field("selector", T.ref("LabelSelector")),
    field("template", T.ref("PodTemplateSpec")),
    field("strategy", optional(T.ref("DeploymentStrategy")))
])

LabelSelector = record("LabelSelector", [
    field("match_labels", map_of(T.string, T.string))
])

PodTemplateSpec = record("PodTemplateSpec", [
    field("metadata", T.ref("ObjectMeta")),
    field("spec", T.ref("PodSpec"))
])
