use crate::{define_obj_type, ns, objc};

define_obj_type!(
    #[doc(alias = "CLCondition")]
    pub Condition(ns::Id)
);

impl Condition {
    #[objc::available(macos = 14.0, ios = 17.0)]
    crate::define_cls!(sym CLCondition);
}
