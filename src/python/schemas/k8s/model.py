# schemas/k8s/model.py
from hydra.model import Model, TypeConstraints, ValueConstraints
import re

K8sModel = Model(
    name="kubernetes",
    
    type_constraints=TypeConstraints(
        supports_record=True,
        supports_union=True,       # for enums
        supports_list=True,
        supports_optional=True,
        supports_map=True,         # for labels/annotations
        supports_forall=False,     # no polymorphism in YAML
        supports_function=False    # no lambdas in manifests
    ),
    
    value_constraints=ValueConstraints(
        validators={
            "name": lambda n: bool(re.match(
                r"^[a-z0-9]([-a-z0-9]*[a-z0-9])?$", n
            )),
            "label_key": lambda k: len(k) <= 63,
            "annotation_value": lambda v: len(v.encode()) <= 256 * 1024
        }
    )
)
