# schemas/sysml/constraints.py
from hydra.constraints import cardinality, value_pattern, path_equation

# Cardinality constraints
package_member_count = cardinality(
    path="Package.members",
    min_count=0,
    max_count=None  # Unbounded
)

# Value constraints
element_name_pattern = value_pattern(
    path="Element.element_name",
    pattern=r"^[A-Za-z_][A-Za-z0-9_]*$"
)

multiplicity_bounds = lambda m: m.lower <= (m.upper or float('inf'))

# Path equations (semantic relationships)
# Part ownership is transitive
ownership_transitivity = path_equation(
    lhs=["owner", "owner"],
    rhs=["owner"]
)
