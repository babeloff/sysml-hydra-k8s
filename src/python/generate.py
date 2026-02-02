# generate.py
from hydra.codegen import PythonCodegen
from schemas import sysml, k8s

codegen = PythonCodegen(
    output_dir="src/sysml_k8s/generated",
    type_hints=True,
    pydantic_models=True
)

# Generate Python types from Hydra schemas
codegen.generate_types(sysml.all_types, module="sysml_types")
codegen.generate_types(k8s.all_types, module="k8s_types")

# Generate coder implementations
codegen.generate_coders(
    coders=[PartToDeployment, ConnectionToService, ...],
    module="transformations"
)
