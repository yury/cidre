use crate::{arc, define_obj_type, ns, objc};

define_obj_type!(
    /// Haptics for a value clicking into place, as a picker's wheel or a snap does.
    #[doc(alias = "UISelectionFeedbackGenerator")]
    pub SelectionFeedbackGenerator(ns::Id),
    sym UISelectionFeedbackGenerator
);

impl SelectionFeedbackGenerator {
    /// Wakes the Taptic Engine, so the next feedback plays without delay.
    #[objc::msg_send(prepare)]
    pub fn prepare(&self);

    #[objc::msg_send(selectionChanged)]
    pub fn selection_changed(&self);
}

#[doc(alias = "UIImpactFeedbackStyle")]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(isize)]
pub enum ImpactFeedbackStyle {
    Light,
    Medium,
    Heavy,
    Soft,
    Rigid,
}

define_obj_type!(
    /// Haptics for things meeting: a toggle flipped, a view snapping into place.
    #[doc(alias = "UIImpactFeedbackGenerator")]
    pub ImpactFeedbackGenerator(ns::Id),
    sym UIImpactFeedbackGenerator
);

impl arc::A<ImpactFeedbackGenerator> {
    #[objc::msg_send(initWithStyle:)]
    pub fn init_with_style(self, style: ImpactFeedbackStyle) -> arc::R<ImpactFeedbackGenerator>;
}

impl ImpactFeedbackGenerator {
    pub fn with_style(style: ImpactFeedbackStyle) -> arc::R<Self> {
        Self::alloc().init_with_style(style)
    }

    /// Wakes the Taptic Engine, so the next feedback plays without delay.
    #[objc::msg_send(prepare)]
    pub fn prepare(&self);

    #[objc::msg_send(impactOccurred)]
    pub fn impact_occurred(&self);

    /// `intensity` from 0 to 1.
    #[objc::msg_send(impactOccurredWithIntensity:)]
    pub fn impact_occurred_with_intensity(&self, intensity: crate::cg::Float);
}

#[doc(alias = "UINotificationFeedbackType")]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(isize)]
pub enum NotificationFeedbackType {
    Success,
    Warning,
    Error,
}

define_obj_type!(
    /// Haptics for how something ended: done, a warning, a failure.
    #[doc(alias = "UINotificationFeedbackGenerator")]
    pub NotificationFeedbackGenerator(ns::Id),
    sym UINotificationFeedbackGenerator
);

impl NotificationFeedbackGenerator {
    /// Wakes the Taptic Engine, so the next feedback plays without delay.
    #[objc::msg_send(prepare)]
    pub fn prepare(&self);

    #[objc::msg_send(notificationOccurred:)]
    pub fn notification_occurred(&self, ty: NotificationFeedbackType);
}
