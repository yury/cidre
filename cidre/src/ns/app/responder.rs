use crate::{arc, define_obj_type, ns, objc};

define_obj_type!(
    pub Responder(ns::Id),
    sym NSResponder
);

impl Responder {
    #[objc::msg_send(nextResponder)]
    pub fn next_responder(&self) -> Option<arc::R<ns::Responder>>;

    #[objc::msg_send(setNextResponder:)]
    pub fn set_next_responder(&mut self, responder: Option<&ns::Responder>);

    /// Turns key events into commands (`insertText:`, `cancelOperation:`, ...)
    /// sent through `doCommandBySelector:`, up the responder chain.
    #[objc::msg_send(interpretKeyEvents:)]
    pub fn interpret_key_events(&mut self, events: &ns::Array<ns::Event>);

    #[objc::msg_send(scrollWheel:)]
    pub fn scroll_wheel(&mut self, event: &ns::Event);

    /// Whether the responder tracks swipes along `axis` from scroll events: a scroll
    /// view under it then passes those it does not scroll by up the chain, rather than
    /// keeping them for its bounce. `false` by default.
    #[objc::msg_send(wantsScrollEventsForSwipeTrackingOnAxis:)]
    pub fn wants_scroll_events_for_swipe_tracking_on_axis(
        &self,
        axis: ns::EventGestureAxis,
    ) -> bool;

    /// Sends `action` to the first responder in the chain from this one
    /// that responds to it; whether one did.
    #[objc::msg_send(tryToPerform:with:)]
    pub fn try_to_perform_with(&mut self, action: &objc::Sel, obj: Option<&ns::Id>) -> bool;

    /// The contextual menu: a right-click or a Control-click shows it.
    #[objc::msg_send(menu)]
    pub fn menu(&self) -> Option<arc::R<ns::Menu>>;

    #[objc::msg_send(setMenu:)]
    pub fn set_menu(&mut self, val: Option<&ns::Menu>);
}
