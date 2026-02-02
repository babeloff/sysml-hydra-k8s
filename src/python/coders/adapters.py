# coders/adapters.py
from hydra.adapter import TypeAdapter
from dataclasses import dataclass
from typing import Callable, Generic, TypeVar
from enum import Enum

T = TypeVar('T')
U = TypeVar('U')

class LossinessLevel(Enum):
    LOSSLESS = "lossless"
    LOSSY = "lossy"
    UNMAPPABLE = "unmappable"

@dataclass
class TraceableMapping(Generic[T, U]):
    """Mapping with traceability information."""
    source: T
    target: U
    lossiness: LossinessLevel
    notes: list[str]

@dataclass  
class AdaptedType(Generic[T, U]):
    """Result of type adaptation."""
    target_type: type[U]
    encode: Callable[[T], U]
    decode: Callable[[U], T]
    lossiness: LossinessLevel

def adapt_requirement_for_k8s(req_type: type) -> AdaptedType:
    """
    Adapt SysML Requirement type for K8s.
    K8s doesn't have requirements; encode as annotations.
    """
    import json
    
    def encode(req) -> tuple[str, str]:
        key = f"sysml.requirement/{req.element.element_name}"
        value = json.dumps(req.dict())
        return (key, value)
    
    def decode(annotation: tuple[str, str]):
        key, value = annotation
        data = json.loads(value)
        return Requirement(**data)
    
    return AdaptedType(
        target_type=tuple[str, str],
        encode=encode,
        decode=decode,
        lossiness=LossinessLevel.LOSSLESS  # JSON preserves all info
    )
