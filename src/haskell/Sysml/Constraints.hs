-- | λG constraint patterns for SysML
module Sysml.Constraints where

-- Example: Part ownership is transitive
-- owner; owner = owner; owner; owner  (transitivity)

-- Example: Connection ends must refer to parts in scope  
-- connectionEnd; target ∈ owner; members
