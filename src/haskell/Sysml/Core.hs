-- | SysML Element base type (similar to λG's nominally-typed terms)
module Sysml.Core where

-- Base element with identity and ownership
Element := record{
  elementId : String,
  elementName : String?,
  elementOwner : ElementRef?,
  elementAnnotations : [Annotation]
}

-- Package as a graph container (maps to λG let-terms)
Package := record{
  packageElement : Element,
  packageMembers : [Member],
  packageImports : [Import]
}

-- Part definition with multiplicity
Part := record{
  partElement : Element,
  partType : TypeRef?,
  partMultiplicity : Multiplicity,
  partNestedParts : [Part],
  partPorts : [Port]
}

-- Multiplicity as bounds (maps to list constraints)
Multiplicity := record{
  multiplicityLower : Int,
  multiplicityUpper : Int?  -- Nothing means unbounded
}

-- Connection as graph edge
Connection := record{
  connectionElement : Element,
  connectionEnds : [ConnectionEnd],
  connectionType : TypeRef?
}

ConnectionEnd := record{
  endRole : String?,
  endTarget : ElementRef,
  endMultiplicity : Multiplicity
}
