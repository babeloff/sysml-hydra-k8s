-- | Primary coder: SysML Part → K8s Deployment
module Coders.SysmlK8s where

partToDeployment :: Coder Sysml.Part K8s.Deployment
partToDeployment = Coder{
  encode = \part -> 
    let meta = ObjectMeta{
          metaName = toLowerKebab (elementName (partElement part)),
          metaNamespace = Just (packageToNamespace (elementOwner (partElement part))),
          metaLabels = partLabelsToK8s part,
          metaAnnotations = partAnnotationsToK8s part
        }
        spec = DeploymentSpec{
          specReplicas = multiplicityToReplicas (partMultiplicity part),
          specSelector = LabelSelector{
            selectorMatchLabels = [("app", elementName (partElement part))]
          },
          specTemplate = PodTemplateSpec{
            templateMetadata = meta,
            templateSpec = partToPodSpec part
          }
        }
    in Resource{
         resourceTypeMeta = TypeMeta{typeApiVersion = "apps/v1", typeKind = "Deployment"},
         resourceMetadata = meta,
         resourceSpec = spec,
         resourceStatus = Nothing
       },
       
  decode = \deployment ->
    Part{
      partElement = Element{
        elementId = metaUid (resourceMetadata deployment),
        elementName = Just (metaName (resourceMetadata deployment)),
        elementOwner = namespaceToPackageRef (metaNamespace (resourceMetadata deployment)),
        elementAnnotations = k8sAnnotationsToSysml (metaAnnotations (resourceMetadata deployment))
      },
      partType = Nothing,  -- Infer from container images
      partMultiplicity = replicasToMultiplicity (specReplicas (resourceSpec deployment)),
      partNestedParts = containersToNestedParts (specTemplate (resourceSpec deployment)),
      partPorts = containerPortsToSysmlPorts (specTemplate (resourceSpec deployment))
    }
}

-- Helper coders compose into the main coder
multiplicityToReplicas :: Coder Multiplicity Int
packageToNamespace :: Coder Package String
connectionToService :: Coder Connection K8s.Service
portToContainerPort :: Coder Sysml.Port K8s.ContainerPort
