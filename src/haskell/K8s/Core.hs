-- | Kubernetes core types following λG-Core conventions
module K8s.Core where

-- TypeMeta identifies the resource kind (λG nominal type info)
TypeMeta := record{
  typeApiVersion : String,
  typeKind : String
}

-- ObjectMeta provides identity (λG element naming)
ObjectMeta := record{
  metaName : String,
  metaNamespace : String?,
  metaLabels : Map String String,
  metaAnnotations : Map String String,
  metaUid : String?,
  metaResourceVersion : String?
}

-- Generic resource wrapper (λG parameterized type)
Resource := λa. record{
  resourceTypeMeta : TypeMeta,
  resourceMetadata : ObjectMeta,
  resourceSpec : a,
  resourceStatus : Status?
}

-- Status follows K8s conventions
Status := record{
  statusConditions : [Condition],
  statusObservedGeneration : Int?
}

Condition := record{
  conditionType : String,
  conditionStatus : ConditionStatus,
  conditionReason : String?,
  conditionMessage : String?,
  conditionLastTransitionTime : Timestamp?
}

ConditionStatus := union{
  statusTrue : 1,
  statusFalse : 1,
  statusUnknown : 1
}
