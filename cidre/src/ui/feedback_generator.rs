use crate::{arc, cg, define_obj_type, ns, objc, ui};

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

define_obj_type!(
    /// Haptics for drawing on a canvas: what is moved lining up with a guide, a path closing.
    /// An Apple Pencil Pro plays them in the hand.
    #[doc(alias = "UICanvasFeedbackGenerator")]
    pub CanvasFeedbackGenerator(ns::Id),
    sym UICanvasFeedbackGenerator
);

impl CanvasFeedbackGenerator {
    /// A generator attached to `view`: its feedback's locations are in that view.
    #[objc::msg_send(feedbackGeneratorForView:)]
    pub fn with_view(view: &ui::View) -> arc::R<Self>;

    /// Wakes the Taptic Engine, so the next feedback plays without delay.
    #[objc::msg_send(prepare)]
    pub fn prepare(&self);

    /// What is dragged lined up with a guide or a ruler, or clicked into a step.
    #[objc::msg_send(alignmentOccurredAtLocation:)]
    pub fn alignment_occurred_at(&self, location: cg::Point);

    /// A drawn path closed, or a shape was recognized.
    #[objc::msg_send(pathCompletedAtLocation:)]
    pub fn path_completed_at(&self, location: cg::Point);
}
