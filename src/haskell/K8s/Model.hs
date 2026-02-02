-- | K8s language constraints (what types/terms are valid)
module K8s.Model where

K8sModel := Model{
  -- Supported type constructors
  typeConstraints = {
    supportsRecord = True,
    supportsUnion = True,      -- for enums
    supportsList = True,
    supportsOptional = True,
    supportsMap = True,        -- for labels/annotations
    supportsForall = False,    -- no polymorphism in YAML
    supportsFunction = False   -- no lambdas in manifests
  },
  
  -- Value constraints
  valueConstraints = {
    namePattern = "[a-z0-9]([-a-z0-9]*[a-z0-9])?",
    labelKeyMaxLength = 63,
    annotationValueMaxSize = 256KB
  }
}
