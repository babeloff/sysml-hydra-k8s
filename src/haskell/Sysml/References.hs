-- | Reference using λG dependency path concept
module Sysml.References where

ElementRef := union{
  refById : String,           -- Direct ID reference
  refByPath : QualifiedName,  -- Qualified name path
  refInline : Element         -- Embedded element
}

QualifiedName := [String]     -- Namespace path segments
