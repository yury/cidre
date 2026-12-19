use crate::{define_obj_type, ui};

#[cfg(target_os = "ios")]
use crate::{arc, objc};

define_obj_type!(
    #[doc(alias = "UIWindowSceneProminentPlacement")]
    pub WindowSceneProminentPlacement(ui::WindowScenePlacement)
);

#[cfg(target_os = "ios")]
impl WindowSceneProminentPlacement {
    #[objc::available(ios = 17.0)]
    crate::define_cls!(sym UIWindowSceneProminentPlacement);

    #[objc::msg_send(prominentPlacement)]
    #[objc::available(ios = 17.0)]
    pub fn new() -> arc::R<Self>;
}
