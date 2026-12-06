use crate::{arc, define_obj_type, ns, objc};

/// Names the view controller that shows an arranged object.
#[doc(alias = "NSPageControllerObjectIdentifier")]
pub type PageControllerObjId = ns::String;

/// How pages move as one takes another's place.
#[doc(alias = "NSPageControllerTransitionStyle")]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(isize)]
pub enum PageControllerTransitionStyle {
    /// Pages are stacked on top of each other. Pages animate out to the right to reveal
    /// the previous page. Next pages animate in from the right (as Safari's history);
    /// the default.
    #[doc(alias = "NSPageControllerTransitionStyleStackHistory")]
    StackHistory = 0,
    /// Pages are stacked on top of each other. Pages animate out to the left to reveal
    /// the next page. Previous pages animate in from the left (as Preview's pages).
    #[doc(alias = "NSPageControllerTransitionStyleStackBook")]
    StackBook = 1,
    /// Each page is laid out next to each other in one long horizontal strip.
    #[doc(alias = "NSPageControllerTransitionStyleHorizontalStrip")]
    HorizontalStrip = 2,
}

define_obj_type!(
    #[doc(alias = "NSPageController")]
    pub PageController(ns::ViewController),
    sym NSPageController
);

impl ns::AnimatablePropContainer for PageController {}

impl PageController {
    #[objc::msg_send(delegate)]
    pub fn delegate(&self) -> Option<arc::R<AnyPageControllerDelegate>>;

    /// The delegate is not retained.
    #[objc::msg_send(setDelegate:)]
    pub fn set_delegate<D: PageControllerDelegate>(&mut self, val: Option<&D>);

    /// The view controller of the selected arranged object. `None` if the delegate
    /// supplies no view controllers.
    #[objc::msg_send(selectedViewController)]
    pub fn selected_vc(&self) -> Option<arc::R<ns::ViewController>>;

    #[objc::msg_send(transitionStyle)]
    pub fn transition_style(&self) -> PageControllerTransitionStyle;

    #[objc::msg_send(setTransitionStyle:)]
    pub fn set_transition_style(&mut self, val: PageControllerTransitionStyle);

    /// All the displayed objects. Left unset, [`Self::navigate_forward_to_obj`] makes a
    /// history of it as the user navigates.
    #[objc::msg_send(arrangedObjects)]
    pub fn arranged_objs(&self) -> arc::R<ns::Array<ns::Id>>;

    #[objc::msg_send(setArrangedObjects:)]
    pub fn set_arranged_objs(&mut self, val: &ns::Array<ns::Id>);

    /// The index of the arranged object on display. Set through
    /// [`ns::AnimatablePropContainer::animator`] the change animates, and
    /// [`Self::complete_transition`] is the caller's to call when the animation ends.
    #[objc::msg_send(selectedIndex)]
    pub fn selected_index(&self) -> ns::Integer;

    #[objc::msg_send(setSelectedIndex:)]
    pub fn set_selected_index(&mut self, val: ns::Integer);

    /// Clears the arranged objects after the selected index, adds `obj` to them and
    /// selects it.
    #[objc::msg_send(navigateForwardToObject:)]
    pub fn navigate_forward_to_obj(&mut self, obj: &ns::Id);

    /// Hides the transition view used for animation and shows the selected view
    /// controller's view. Generally called from
    /// [`PageControllerDelegate::page_controller_did_end_live_transition`].
    #[objc::msg_send(completeTransition)]
    pub fn complete_transition(&mut self);

    /// Animated; the delegate's live transition methods are called.
    #[objc::msg_send(navigateBack:)]
    pub fn navigate_back(&mut self, sender: Option<&ns::Id>);

    /// Animated; the delegate's live transition methods are called.
    #[objc::msg_send(navigateForward:)]
    pub fn navigate_forward(&mut self, sender: Option<&ns::Id>);

    /// Animated; the delegate's live transition methods are called. `sender` must
    /// respond to `integerValue`.
    #[objc::msg_send(takeSelectedIndexFrom:)]
    pub fn take_selected_index_from(&mut self, sender: Option<&ns::Id>);
}

/// History mode: the page controller manages the arranged objects and the snapshots,
/// with the first two methods left out. Custom mode: with the arranged objects set by
/// hand, or for more control, the first two methods are required.
#[objc::protocol(NSPageControllerDelegate)]
pub trait PageControllerDelegate: objc::Obj {
    /// The identifier of the view controller that owns a view to display `obj`. With no
    /// unused view controller for it, one is asked for with
    /// [`Self::page_controller_vc_for_id`].
    #[objc::optional]
    #[objc::msg_send(pageController:identifierForObject:)]
    fn page_controller_id_for_obj(
        &mut self,
        page_controller: &mut PageController,
        obj: &ns::Id,
    ) -> arc::R<PageControllerObjId>;

    /// Called whenever another view controller is required: the page controller caches
    /// as many as it takes. It may become the selected view controller after a transition.
    #[objc::optional]
    #[objc::msg_send(pageController:viewControllerForIdentifier:)]
    fn page_controller_vc_for_id(
        &mut self,
        page_controller: &mut PageController,
        id: &PageControllerObjId,
    ) -> arc::R<ns::ViewController>;

    /// Only for view frames that differ between the arranged objects; must return at
    /// once. `obj` is `None` for the default frame.
    #[objc::optional]
    #[objc::msg_send(pageController:frameForObject:)]
    fn page_controller_frame_for_obj(
        &mut self,
        page_controller: &mut PageController,
        obj: Option<&ns::Id>,
    ) -> ns::Rect;

    /// Prepares `vc` and its view for drawing `obj` (`None` to cache a rendering of a
    /// default view controller). Left out, `vc`'s represented object is set to `obj`.
    #[objc::optional]
    #[objc::msg_send(pageController:prepareViewController:withObject:)]
    fn page_controller_prepare_vc_with_obj(
        &mut self,
        page_controller: &mut PageController,
        vc: &mut ns::ViewController,
        obj: Option<&ns::Id>,
    );

    /// Sent when any page transition is completed.
    #[objc::optional]
    #[objc::msg_send(pageController:didTransitionToObject:)]
    fn page_controller_did_transition_to_obj(
        &mut self,
        page_controller: &mut PageController,
        obj: &ns::Id,
    );

    /// Sent when the user begins a transition, with a swipe or one of the navigation
    /// actions.
    #[objc::optional]
    #[objc::msg_send(pageControllerWillStartLiveTransition:)]
    fn page_controller_will_start_live_transition(&mut self, page_controller: &mut PageController);

    /// Sent when a transition's animation completes, of a swipe or one of the navigation
    /// actions. The content view is still hidden: call
    /// [`PageController::complete_transition`] when the content is ready to show.
    #[objc::optional]
    #[objc::msg_send(pageControllerDidEndLiveTransition:)]
    fn page_controller_did_end_live_transition(&mut self, page_controller: &mut PageController);
}

define_obj_type!(pub AnyPageControllerDelegate(ns::Id));

impl PageControllerDelegate for AnyPageControllerDelegate {}

#[cfg(test)]
mod tests {
    use crate::ns;

    #[test]
    fn basics() {
        let mut pages = ns::PageController::new();
        assert_eq!(
            pages.transition_style(),
            ns::PageControllerTransitionStyle::StackHistory
        );
        assert!(pages.delegate().is_none());
        assert!(pages.selected_vc().is_none());
        assert!(pages.arranged_objs().is_empty());
        pages.set_transition_style(ns::PageControllerTransitionStyle::HorizontalStrip);
        assert_eq!(
            pages.transition_style(),
            ns::PageControllerTransitionStyle::HorizontalStrip
        );
    }
}
