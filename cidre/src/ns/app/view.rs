#[cfg(feature = "ca")]
use crate::ca;
use crate::{arc, cg, define_obj_type, define_opts, ns, objc};

#[doc(alias = "NSViewLayerContentsPlacement")]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(isize)]
pub enum ViewLayerContentsPlacement {
    ScaleAxesIndependently = 0,
    ScaleProportionallyToFit = 1,
    ScaleProportionallyToFill = 2,
    Center = 3,
    Top = 4,
    TopRight = 5,
    Right = 6,
    BottomRight = 7,
    Bottom = 8,
    BottomLeft = 9,
    Left = 10,
    TopLeft = 11,
}

define_opts!(
    #[doc(alias = "NSAutoresizingMaskOptions")]
    pub AutoresizingMaskOpts(usize)
);
impl AutoresizingMaskOpts {
    #[doc(alias = "NSViewNotSizable")]
    pub const NON_SIZEABLE: Self = Self(0);

    #[doc(alias = "NSViewMinXMargin")]
    pub const MIN_X_MARGIN: Self = Self(1);

    #[doc(alias = "NSViewWidthSizable")]
    pub const WIDTH_SIZABLE: Self = Self(2);

    #[doc(alias = "NSViewMaxXMargin")]
    pub const MAX_X_MARGIN: Self = Self(4);

    #[doc(alias = "NSViewMinYMargin")]
    pub const MIN_Y_MARGIN: Self = Self(8);

    #[doc(alias = "NSViewHeightSizable")]
    pub const HEIGHT_SIZABLE: Self = Self(16);

    #[doc(alias = "NSViewMaxYMargin")]
    pub const MAX_Y_MARGIN: Self = Self(32);
}

define_obj_type!(
    #[doc(alias = "NSView")]
    pub View(ns::Responder),
    sym NSView
);

impl View {
    #[objc::msg_send(beginDraggingSessionWithItems:gesture:source:)]
    #[objc::available(macos = 27.0)]
    pub fn begin_dragging_session_with_gesture<S: ns::DraggingSrc>(
        &self,
        items: &ns::Array<ns::DraggingItem>,
        gesture: &ns::GestureRecognizer,
        source: &S,
    ) -> Option<arc::R<ns::DraggingSession>>;

    #[objc::msg_send(addTrackingArea:)]
    pub fn add_tracking_area(&mut self, area: &ns::TrackingArea);

    #[objc::msg_send(removeTrackingArea:)]
    pub fn remove_tracking_area(&mut self, area: &ns::TrackingArea);

    #[objc::msg_send(trackingAreas)]
    pub fn tracking_areas(&self) -> arc::R<ns::Array<ns::TrackingArea>>;

    #[objc::msg_send(visibleRect)]
    pub fn visible_rect(&self) -> ns::Rect;

    #[objc::init(initWithFrame:)]
    pub fn init_with_frame(self, frame: ns::Rect) -> arc::R<View>;

    pub fn with_frame(frame: ns::Rect) -> arc::R<Self> {
        Self::alloc().init_with_frame(frame)
    }

    #[objc::msg_send(window)]
    pub fn window(&self) -> Option<arc::R<ns::Window>>;

    #[objc::msg_send(superview)]
    pub fn superview(&self) -> Option<arc::R<Self>>;

    #[objc::msg_send(subviews)]
    pub fn subviews(&self) -> arc::R<ns::Array<Self>>;

    #[objc::msg_send(isDescendantOf:)]
    pub fn is_descendant_of(&self, view: &ns::View) -> bool;

    #[objc::msg_send(ancestorSharedWithView:)]
    pub fn ancestor_shared_with_view(&self, view: &ns::View) -> Option<arc::R<Self>>;

    #[objc::msg_send(opaqueAncestor)]
    pub fn opaque_ancestor(&self) -> Option<arc::R<Self>>;

    #[objc::msg_send(isHidden)]
    pub fn is_hidden(&self) -> bool;

    #[objc::msg_send(setHidden:)]
    pub fn set_hidden(&mut self, val: bool);

    /// Whether the view clips its drawing and its subviews to its bounds: off by default
    /// since macOS 14.
    #[objc::msg_send(clipsToBounds)]
    pub fn clips_to_bounds(&self) -> bool;

    #[objc::msg_send(setClipsToBounds:)]
    pub fn set_clips_to_bounds(&mut self, val: bool);

    /// The text shown when the pointer rests over the view.
    #[objc::msg_send(toolTip)]
    pub fn tool_tip(&self) -> Option<arc::R<ns::String>>;

    #[objc::msg_send(setToolTip:)]
    pub fn set_tool_tip(&mut self, val: Option<&ns::String>);

    #[objc::msg_send(isHiddenOrHasHiddenAncestor)]
    pub fn is_hidden_or_has_hidden_ancestor(&self) -> bool;

    #[objc::msg_send(focusRingType)]
    pub fn focus_ring_type(&self) -> FocusRingType;

    #[objc::msg_send(setFocusRingType:)]
    pub fn set_focus_ring_type(&mut self, val: FocusRingType);

    #[objc::msg_send(addSubview:)]
    pub fn add_subview(&mut self, subview: &ns::View);

    #[objc::msg_send(addSubview:positioned:relativeTo:)]
    pub fn add_subview_positioned_relative_to(
        &mut self,
        subview: &ns::View,
        place: ns::WindowOrderingMode,
        other_view: Option<&ns::View>,
    );

    #[objc::msg_send(addGestureRecognizer:)]
    pub fn add_gesture_recognizer(&mut self, gr: &ns::GestureRecognizer);

    #[objc::msg_send(removeGestureRecognizer:)]
    pub fn remove_gesture_recognizer(&mut self, gr: &ns::GestureRecognizer);

    #[objc::msg_send(removeFromSuperview)]
    pub fn remove_from_superview(&mut self);

    #[objc::msg_send(replaceSubview:with:)]
    pub fn replace_subview_with(&mut self, old: &ns::View, new: &ns::View);

    #[objc::msg_send(removeFromSuperviewWithoutNeedingDisplay)]
    pub fn remove_from_superview_without_needing_display(&mut self);

    #[objc::msg_send(viewDidChangeBackingProperties)]
    pub fn view_did_change_backing_properties(&mut self);

    #[cfg(feature = "ca")]
    #[objc::msg_send(layer)]
    pub fn layer(&self) -> Option<arc::R<ca::Layer>>;

    #[cfg(feature = "ca")]
    #[objc::msg_send(setLayer:)]
    pub fn set_layer(&mut self, val: Option<&ca::Layer>);

    /// How the layer's contents are placed while its size differs from theirs.
    #[objc::msg_send(layerContentsPlacement)]
    pub fn layer_contents_placement(&self) -> ViewLayerContentsPlacement;

    #[objc::msg_send(setLayerContentsPlacement:)]
    pub fn set_layer_contents_placement(&mut self, val: ViewLayerContentsPlacement);

    #[objc::msg_send(wantsLayer)]
    pub fn wants_layer(&self) -> bool;

    #[objc::msg_send(setWantsLayer:)]
    pub fn set_wants_layer(&mut self, val: bool);

    /// Whether the view posts `notifications::bounds_did_change` when its
    /// bounds change: a clip view's, as it scrolls, for instance.
    #[objc::msg_send(postsBoundsChangedNotifications)]
    pub fn posts_bounds_changed_notifications(&self) -> bool;

    #[objc::msg_send(setPostsBoundsChangedNotifications:)]
    pub fn set_posts_bounds_changed_notifications(&mut self, val: bool);

    #[objc::msg_send(postsFrameChangedNotifications)]
    pub fn posts_frame_changed_notifications(&self) -> bool;

    #[objc::msg_send(setPostsFrameChangedNotifications:)]
    pub fn set_posts_frame_changed_notifications(&mut self, val: bool);

    #[objc::msg_send(wantsUpdateLayer)]
    pub fn wants_update_layer(&self) -> bool;

    #[objc::msg_send(needsLayout)]
    pub fn needs_layout(&self) -> bool;

    #[objc::msg_send(setNeedsLayout:)]
    pub fn set_needs_layout(&mut self, val: bool);

    /// The smallest size that satisfies the view's constraints.
    #[objc::msg_send(fittingSize)]
    pub fn fitting_size(&self) -> ns::Size;

    /// Lays out the view and its descendants now, if any needs layout.
    #[objc::msg_send(layoutSubtreeIfNeeded)]
    pub fn layout_subtree_if_needed(&mut self);

    #[objc::msg_send(alphaValue)]
    pub fn alpha_value(&self) -> cg::Float;

    #[objc::msg_send(setAlphaValue:)]
    pub fn set_alpha_value(&mut self, val: cg::Float);

    #[objc::msg_send(frame)]
    pub fn frame(&self) -> ns::Rect;

    #[objc::msg_send(setFrame:)]
    pub fn set_frame(&mut self, frame: ns::Rect);

    #[objc::msg_send(bounds)]
    pub fn bounds(&self) -> ns::Rect;

    #[objc::msg_send(setBounds:)]
    pub fn set_bounds(&mut self, bounds: ns::Rect);

    #[objc::msg_send(setFrameOrigin:)]
    pub fn set_frame_origin(&mut self, origin: cg::Point);

    #[objc::msg_send(setFrameSize:)]
    pub fn set_frame_size(&mut self, size: cg::Size);

    #[objc::msg_send(setBoundsOrigin:)]
    pub fn set_bounds_origin(&mut self, origin: cg::Point);

    /// Scrolls the nearest enclosing clip view so that `point`, in this
    /// view's coordinates, is at the origin of the clip view's bounds.
    #[objc::msg_send(scrollPoint:)]
    pub fn scroll_point(&mut self, point: cg::Point);

    #[objc::msg_send(setBoundsSize:)]
    pub fn set_bounds_size(&mut self, size: cg::Size);

    /// The rotation of the frame rectangle in degrees, around its origin. Default is 0.
    #[objc::msg_send(frameRotation)]
    pub fn frame_rotation(&self) -> cg::Float;

    #[objc::msg_send(setFrameRotation:)]
    pub fn set_frame_rotation(&mut self, val: cg::Float);

    /// The rotation of the frame rectangle in degrees, around its center.
    #[objc::msg_send(frameCenterRotation)]
    pub fn frame_center_rotation(&self) -> cg::Float;

    #[objc::msg_send(setFrameCenterRotation:)]
    pub fn set_frame_center_rotation(&mut self, val: cg::Float);

    /// The rotation of the bounds rectangle in degrees. Default is 0.
    #[objc::msg_send(boundsRotation)]
    pub fn bounds_rotation(&self) -> cg::Float;

    #[objc::msg_send(setBoundsRotation:)]
    pub fn set_bounds_rotation(&mut self, val: cg::Float);

    #[objc::msg_send(convertRectToBacking:)]
    pub fn convert_rect_to_backing(&self, rect: ns::Rect) -> ns::Rect;

    #[objc::msg_send(convertRectFromBacking:)]
    pub fn convert_rect_from_backing(&self, rect: ns::Rect) -> ns::Rect;

    #[objc::msg_send(convertPointToBacking:)]
    pub fn convert_point_to_backing(&self, point: cg::Point) -> cg::Point;

    #[objc::msg_send(convertPointFromBacking:)]
    pub fn convert_point_from_backing(&self, point: cg::Point) -> cg::Point;

    #[objc::msg_send(convertSizeToBacking:)]
    pub fn convert_size_to_backing(&self, size: cg::Size) -> cg::Size;

    #[objc::msg_send(convertSizeFromBacking:)]
    pub fn convert_size_from_backing(&self, size: cg::Size) -> cg::Size;

    #[objc::msg_send(isOpaque)]
    pub fn is_opaque(&self) -> bool;

    /// Whether the view's coordinate system has its origin at the top left.
    #[objc::msg_send(isFlipped)]
    pub fn is_flipped(&self) -> bool;

    #[objc::msg_send(convertPoint:fromView:)]
    pub fn convert_point_from_view(
        &self,
        point: cg::Point,
        from_view: Option<&ns::View>,
    ) -> cg::Point;

    #[objc::msg_send(convertRect:fromView:)]
    pub fn convert_rect_from_view(&self, rect: ns::Rect, from_view: Option<&ns::View>) -> ns::Rect;

    #[objc::msg_send(convertPoint:toView:)]
    pub fn convert_point_to_view(&self, point: cg::Point, to_view: Option<&ns::View>) -> cg::Point;

    #[objc::msg_send(convertRect:toView:)]
    pub fn convert_rect_to_view(&self, rect: ns::Rect, to_view: Option<&ns::View>) -> ns::Rect;

    #[objc::msg_send(autoresizingMask)]
    pub fn autoresizing_mask(&self) -> ns::AutoresizingMaskOpts;

    #[objc::msg_send(setAutoresizingMask:)]
    pub fn set_autoresizing_mask(&mut self, mask: ns::AutoresizingMaskOpts);

    #[objc::msg_send(autoresizesSubviews)]
    pub fn autoresizes_subviews(&self) -> bool;

    #[objc::msg_send(setAutoresizesSubviews:)]
    pub fn set_autoresizes_subviews(&mut self, val: bool);

    #[objc::msg_send(needsDisplay)]
    pub fn needs_display(&self) -> bool;

    #[objc::msg_send(setNeedsDisplay:)]
    pub fn set_needs_display(&mut self, val: bool);

    #[objc::msg_send(display)]
    pub fn display(&mut self);

    #[objc::msg_send(displayIfNeeded)]
    pub fn display_if_needed(&mut self);
}

/// Auto Layout
impl View {
    /// Whether the view's autoresizing mask is turned into constraints. Default is
    /// true; turn it off for views placed with constraints.
    #[objc::msg_send(translatesAutoresizingMaskIntoConstraints)]
    pub fn translates_autoresizing_mask_into_constraints(&self) -> bool;

    #[objc::msg_send(setTranslatesAutoresizingMaskIntoConstraints:)]
    pub fn set_translates_autoresizing_mask_into_constraints(&mut self, val: bool);

    /// The area not covered by the title bar, toolbar, and overlaid sidebars.
    #[objc::msg_send(safeAreaInsets)]
    #[objc::available(macos = 11.0)]
    pub fn safe_area_insets(&self) -> ns::EdgeInsets;

    #[objc::msg_send(additionalSafeAreaInsets)]
    #[objc::available(macos = 11.0)]
    pub fn additional_safe_area_insets(&self) -> ns::EdgeInsets;

    #[objc::msg_send(setAdditionalSafeAreaInsets:)]
    #[objc::available(macos = 11.0)]
    pub fn set_additional_safe_area_insets(&mut self, val: ns::EdgeInsets);

    /// The frame minus the safe area insets.
    #[objc::msg_send(safeAreaRect)]
    #[objc::available(macos = 11.0)]
    pub fn safe_area_rect(&self) -> ns::Rect;

    #[objc::msg_send(safeAreaLayoutGuide)]
    #[objc::available(macos = 11.0)]
    pub fn safe_area_layout_guide(&self) -> arc::R<ns::LayoutGuide>;

    #[objc::msg_send(layoutMarginsGuide)]
    #[objc::available(macos = 10.11)]
    pub fn layout_margins_guide(&self) -> arc::R<ns::LayoutGuide>;

    #[objc::msg_send(addLayoutGuide:)]
    #[objc::available(macos = 10.11)]
    pub fn add_layout_guide(&mut self, guide: &ns::LayoutGuide);

    #[objc::msg_send(removeLayoutGuide:)]
    #[objc::available(macos = 10.11)]
    pub fn remove_layout_guide(&mut self, guide: &ns::LayoutGuide);

    #[objc::msg_send(layoutGuides)]
    #[objc::available(macos = 10.11)]
    pub fn layout_guides(&self) -> arc::R<ns::Array<ns::LayoutGuide>>;

    #[objc::msg_send(constraints)]
    pub fn constraints(&self) -> arc::R<ns::Array<ns::LayoutConstraint>>;

    #[objc::msg_send(addConstraint:)]
    pub fn add_constraint(&mut self, constraint: &ns::LayoutConstraint);

    #[objc::msg_send(removeConstraint:)]
    pub fn remove_constraint(&mut self, constraint: &ns::LayoutConstraint);

    #[objc::msg_send(hasAmbiguousLayout)]
    pub fn has_ambiguous_layout(&self) -> bool;
}

ns::impl_layout_anchors!(View);
ns::impl_baseline_anchors!(View);

impl ns::AnimatablePropContainer for View {}

#[cfg(test)]
mod tests {
    use crate::{ns, ns::AnimatablePropContainer};

    #[test]
    fn basics() {
        let mut view = ns::View::new();
        assert!(view.layer().is_none());
        view.set_wants_layer(true);
        assert!(view.layer().is_some());
        assert_eq!(view.is_hidden(), false);
        view.set_hidden(true);
        assert_eq!(view.is_hidden(), true);
        let frame = ns::Rect::new(0.0, 0.0, 100.0, 100.0);
        view.set_frame(frame);
        assert_eq!(view.frame(), frame);
        assert_eq!(view.needs_display(), false);
        assert_eq!(view.animator().frame(), frame)
    }
}

pub mod notifications {
    use crate::ns::NotificationName;

    /// Posted by a view whose `posts_frame_changed_notifications` is on.
    #[doc(alias = "NSViewFrameDidChangeNotification")]
    pub fn frame_did_change() -> &'static NotificationName {
        unsafe { NSViewFrameDidChangeNotification }
    }

    /// Posted by a view whose `posts_bounds_changed_notifications` is on.
    #[doc(alias = "NSViewBoundsDidChangeNotification")]
    pub fn bounds_did_change() -> &'static NotificationName {
        unsafe { NSViewBoundsDidChangeNotification }
    }

    #[doc(alias = "NSViewDidUpdateTrackingAreasNotification")]
    pub fn did_update_tracking_areas() -> &'static NotificationName {
        unsafe { NSViewDidUpdateTrackingAreasNotification }
    }

    unsafe extern "C" {
        static NSViewFrameDidChangeNotification: &'static NotificationName;
        static NSViewBoundsDidChangeNotification: &'static NotificationName;
        static NSViewDidUpdateTrackingAreasNotification: &'static NotificationName;
    }
}

#[doc(alias = "NSFocusRingType")]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
#[repr(usize)]
pub enum FocusRingType {
    Default = 0,
    None = 1,
    Exterior = 2,
}
