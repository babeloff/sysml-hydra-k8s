-- | Type adapters for cross-model translation
module Coders.Adapters where

-- SysML supports features K8s doesn't; define adapters
adaptSysmlForK8s :: Type -> (Type_K8s, Term -> Term_K8s, Term_K8s -> Term)

-- Example: SysML requirements have rich structure; K8s uses flat annotations
adaptRequirement :: Coder Sysml.Requirement K8s.Annotation
adaptRequirement = Coder{
  encode = \req ->
    -- Encode requirement as JSON annotation value
    ("requirement/" ++ elementName (reqElement req), 
     toJson req),
  decode = \(key, value) ->
    -- Decode JSON back to requirement
    fromJson value
}

-- Handle information loss with traceability
TraceableMapping := record{
  mappingSource : ElementRef,
  mappingTarget : ResourceRef,
  mappingLossiness : LossinessLevel,
  mappingNotes : [String]
}

LossinessLevel := union{
  lossless : 1,
  lossy : LossInfo,
  unmappable : String
}
