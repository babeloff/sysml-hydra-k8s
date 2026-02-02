# tests/test_roundtrip.py
import pytest
from hypothesis import given, strategies as st
from coders.sysml_k8s import PartToDeployment

coder = PartToDeployment()

def test_roundtrip_lossless():
    """Test that decode(encode(x)) ≈ x for lossless mappings."""
    part = Part(
        element=Element(element_id="p1", element_name="WebServer"),
        multiplicity=Multiplicity(lower=3, upper=3),
        nested_parts=[],
        ports=[]
    )
    
    deployment = coder.encode(part)
    recovered = coder.decode(deployment)
    
    # Check key properties preserved
    assert recovered.element.element_name == part.element.element_name
    assert recovered.multiplicity.upper == part.multiplicity.upper

@given(st.integers(min_value=1, max_value=100))
def test_replicas_roundtrip(replicas: int):
    """Property: replicas round-trip correctly."""
    mult = Multiplicity(lower=replicas, upper=replicas)
    r = coder.multiplicity_to_replicas(mult)
    recovered = coder.replicas_to_multiplicity(r)
    assert recovered.upper == mult.upper
