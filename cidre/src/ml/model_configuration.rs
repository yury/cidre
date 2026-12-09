use crate::{api, arc, define_obj_type, ns, objc};

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
#[doc(alias = "MLComputeUnits")]
#[repr(isize)]
pub enum ComputeUnits {
    #[doc(alias = "MLComputeUnitsCPUOnly")]
    Cpu = 0,
    #[doc(alias = "MLComputeUnitsCPUAndGPU")]
    CpuGpu = 1,
    #[doc(alias = "MLComputeUnitsAll")]
    All = 2,
    #[doc(alias = "MLComputeUnitsCPUAndNeuralEngine")]
    CpuNe = 3,
}

define_obj_type!(
    #[doc(alias = "MLModelConfiguration")]
    pub ModelCfg(ns::Id),
    sym MLModelConfiguration,
    #[api::available(macos = 10.15, ios = 13.0, watchos = 6.0, tvos = 13.0)]
);

impl ModelCfg {
    #[objc::msg_send(modelDisplayName)]
    pub fn model_display_name(&self) -> Option<arc::R<ns::String>>;

    #[objc::msg_send(setModelDisplayName:)]
    pub fn set_model_display_name(&mut self, val: Option<&ns::String>);

    #[objc::msg_send(computeUnits)]
    pub fn compute_units(&self) -> ComputeUnits;

    #[objc::msg_send(setComputeUnits:)]
    pub fn set_compute_units(&mut self, val: ComputeUnits);

    /// Function name that `ml::Model` will use.
    ///
    /// Some model types (e.g. ML Program) support multiple functions in a model asset,
    /// where each `ml::Model` instance is associated with a particular function.
    /// `None` is the default function.
    #[objc::msg_send(functionName)]
    #[api::available(macos = 15.0, ios = 18.0, watchos = 11.0, tvos = 18.0, visionos = 2.0)]
    pub fn fn_name(&self) -> Option<arc::R<ns::String>>;

    #[objc::msg_send(setFunctionName:)]
    #[api::available(macos = 15.0, ios = 18.0, watchos = 11.0, tvos = 18.0, visionos = 2.0)]
    pub fn set_fn_name(&mut self, val: Option<&ns::String>);
}
