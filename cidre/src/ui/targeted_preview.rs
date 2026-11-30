use crate::{arc, define_obj_type, ns, objc, ui};

define_obj_type!(
    /// A view as an interaction shows it: lifted for a menu, under the pointer, dragged.
    #[doc(alias = "UITargetedPreview")]
    pub TargetedPreview(ns::Id),
    sym UITargetedPreview
);

impl arc::A<TargetedPreview> {
    #[objc::msg_send(initWithView:)]
    pub fn init_with_view(self, view: &ui::View) -> arc::R<TargetedPreview>;
}

impl TargetedPreview {
    /// `view` as it is, where it is: in its superview, at its center. It must be in a window.
    pub fn with_view(view: &ui::View) -> arc::R<Self> {
        Self::alloc().init_with_view(view)
    }

    #[objc::msg_send(view)]
    pub fn view(&self) -> arc::R<ui::View>;

    #[objc::msg_send(size)]
    pub fn size(&self) -> crate::cg::Size;
}
