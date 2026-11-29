#[cfg(feature = "blocks")]
use crate::blocks;
#[cfg(feature = "ca")]
use crate::ca;
use crate::{arc, cg, define_obj_type, define_opts, ns, objc, ui};

define_opts!(
    #[doc(alias = "UIViewAnimationOptions")]
    pub ViewAnimationOpts(usize)
);

impl ViewAnimationOpts {
    /// Animate contents (applies to transitions only).
    pub const LAYOUT_SUBVIEWS: Self = Self(1 << 0);

    /// Turn on user interaction while animating.
    pub const ALLOW_USER_INTERACTION: Self = Self(1 << 1);

    /// Start all views from current value, not initial value.
    pub const BEGIN_FROM_CURRENT_STATE: Self = Self(1 << 2);

    /// Repeat animation indefinitely.
    pub const REPEAT: Self = Self(1 << 3);

    /// If repeat, run animation back and forth.
    pub const AUTOREVERSE: Self = Self(1 << 4);

    /// Ignore nested duration.
    pub const OVERRIDE_INHERITED_DURATION: Self = Self(1 << 5);

    /// Ignore nested curve.
    pub const OVERRIDE_INHERITED_CURVE: Self = Self(1 << 6);

    /// Animate contents (applies to transitions only).
    pub const ALLOW_ANIMATED_CONTENT: Self = Self(1 << 7);

    /// Flip to/from hidden state instead of adding/removing.
    pub const SHOW_HIDE_TRANSITION_VIEWS: Self = Self(1 << 8);

    /// Do not inherit any options or animation type.
    pub const OVERRIDE_INHERITED_OPTIONS: Self = Self(1 << 9);

    pub const CURVE_EASE_IN_OUT: Self = Self(0 << 16);
    pub const CURVE_EASE_IN: Self = Self(1 << 16);
    pub const CURVE_EASE_OUT: Self = Self(2 << 16);
    pub const CURVE_LINEAR: Self = Self(3 << 16);

    pub const TRANSITION_NONE: Self = Self(0 << 20);
    pub const TRANSITION_FLIP_FROM_LEFT: Self = Self(1 << 20);
    pub const TRANSITION_FLIP_FROM_RIGHT: Self = Self(2 << 20);
    pub const TRANSITION_CURL_UP: Self = Self(3 << 20);
    pub const TRANSITION_CURL_DOWN: Self = Self(4 << 20);
    pub const TRANSITION_CROSS_DISSOLVE: Self = Self(5 << 20);
    pub const TRANSITION_FLIP_FROM_TOP: Self = Self(6 << 20);
    pub const TRANSITION_FLIP_FROM_BOTTOM: Self = Self(7 << 20);

    pub const PREFERRED_FRAMES_PER_SECOND_DEFAULT: Self = Self(0 << 24);
    pub const PREFERRED_FRAMES_PER_SECOND_60: Self = Self(3 << 24);
    pub const PREFERRED_FRAMES_PER_SECOND_30: Self = Self(7 << 24);
}

define_opts!(
    #[doc(alias = "UIViewAutoresizing")]
    pub ViewAutoresizing(usize)
);

impl ViewAutoresizing {
    pub const NONE: Self = Self(0);
    pub const FLEX_LEFT_MARGIN: Self = Self(1 << 0);
    pub const FLEX_WIDTH: Self = Self(1 << 1);
    pub const FLEX_RIGHT_MARGIN: Self = Self(1 << 2);
    pub const FLEX_TOP_MARGIN: Self = Self(1 << 3);
    pub const FLEX_HEIGHT: Self = Self(1 << 4);
    pub const FLEX_BOTTOM_MARGIN: Self = Self(1 << 5);
}

/// How a view's content is laid out in its bounds.
#[doc(alias = "UIViewContentMode")]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(isize)]
#[non_exhaustive]
pub enum ContentMode {
    ScaleToFill = 0,
    ScaleAspectFit = 1,
    ScaleAspectFill = 2,
    Redraw = 3,
    Center = 4,
}

define_obj_type!(
    #[doc(alias = "UIView")]
    pub View(ns::Id), sym UIView
);

impl View {
    /// Overrides the interface style for this view and its descendants.
    #[objc::msg_send(overrideUserInterfaceStyle)]
    #[objc::available(ios = 13.0, tvos = 13.0)]
    pub fn override_ui_style(&self) -> ui::Style;

    #[objc::msg_send(setOverrideUserInterfaceStyle:)]
    #[objc::available(ios = 13.0, tvos = 13.0)]
    pub fn set_override_ui_style(&mut self, val: ui::Style);

    #[objc::msg_send(cornerConfiguration)]
    #[objc::available(ios = 26.0, tvos = 26.0, visionos = 26.0)]
    pub fn corner_cfg(&self) -> arc::R<ui::CornerCfg>;

    #[objc::msg_send(setCornerConfiguration:)]
    #[objc::available(ios = 26.0, tvos = 26.0, visionos = 26.0)]
    pub fn set_corner_cfg(&mut self, val: &ui::CornerCfg);

    #[cfg(feature = "ca")]
    #[objc::msg_send(layer)]
    pub fn layer(&self) -> arc::R<ca::Layer>;

    #[objc::msg_send(backgroundColor)]
    pub fn background_color(&self) -> Option<arc::R<ui::Color>>;

    #[objc::msg_send(setBackgroundColor:)]
    pub fn set_background_color(&mut self, val: Option<&ui::Color>);

    /// Whether the view promises to fill its bounds with opaque content, so whatever is
    /// behind it need not be drawn.
    #[objc::msg_send(isOpaque)]
    pub fn is_opaque(&self) -> bool;

    #[objc::msg_send(setOpaque:)]
    pub fn set_opaque(&mut self, val: bool);

    #[objc::msg_send(isHidden)]
    pub fn is_hidden(&self) -> bool;

    #[objc::msg_send(setHidden:)]
    pub fn set_hidden(&self, val: bool);

    /// Whether the view confines its subviews to its bounds (its layer's `masksToBounds`).
    #[objc::msg_send(clipsToBounds)]
    pub fn clips_to_bounds(&self) -> bool;

    #[objc::msg_send(setClipsToBounds:)]
    pub fn set_clips_to_bounds(&mut self, val: bool);

    /// Animatable.
    #[objc::msg_send(alpha)]
    pub fn alpha(&self) -> cg::Float;

    /// Animatable. Below 0.01 the view takes no touches.
    #[objc::msg_send(setAlpha:)]
    pub fn set_alpha(&mut self, val: cg::Float);

    #[objc::msg_send(tintColor)]
    pub fn tint_color(&self) -> arc::R<ui::Color>;

    #[objc::msg_send(setTintColor:)]
    pub fn set_tint_color(&mut self, val: Option<&ui::Color>);

    #[objc::msg_send(contentMode)]
    pub fn content_mode(&self) -> ContentMode;

    #[objc::msg_send(setContentMode:)]
    pub fn set_content_mode(&mut self, val: ContentMode);

    #[objc::msg_send(isUserInteractionEnabled)]
    pub fn is_user_interaction_enabled(&self) -> bool;

    #[objc::msg_send(setUserInteractionEnabled:)]
    pub fn set_user_interaction_enabled(&mut self, val: bool);
}

/// UIViewGeometry
impl View {
    /// Animatable. do not use frame if view is transformed since it will not correctly
    /// reflect the actual location of the view. use bounds + center instead.
    #[objc::msg_send(frame)]
    pub fn frame(&self) -> cg::Rect;

    #[objc::msg_send(setFrame:)]
    pub fn set_frame(&mut self, val: cg::Rect);

    /// Use bounds/center and not frame if non-identity transform.
    ///
    /// default bounds is zero origin, frame size. animatable
    #[objc::msg_send(bounds)]
    pub fn bounds(&self) -> cg::Rect;

    #[objc::msg_send(setBounds:)]
    pub fn set_bounds(&mut self, val: cg::Rect);

    /// Center is center of frame, relative to anchorPoint. animatable
    #[objc::msg_send(center)]
    pub fn center(&self) -> cg::Point;

    #[objc::msg_send(setCenter:)]
    pub fn set_center(&self, val: cg::Point);

    #[objc::msg_send(transform)]
    pub fn transform(&self) -> cg::AffineTransform;

    #[objc::msg_send(setTransform:)]
    pub fn set_transform(&mut self, val: cg::AffineTransform);

    #[objc::msg_send(transform3D)]
    pub fn transform_3d(&self) -> ca::Transform3d;

    #[objc::msg_send(setTransform3D:)]
    pub fn set_transform_3d(&mut self, val: ca::Transform3d);

    #[objc::msg_send(contentScaleFactor)]
    pub fn content_scale_factor(&self) -> cg::Float;

    #[objc::msg_send(setContentScaleFactor:)]
    pub fn set_content_scale_factor(&mut self, val: cg::Float);

    #[objc::msg_send(anchorPoint)]
    pub fn anchor_point(&self) -> cg::Point;

    #[objc::msg_send(setAnchorPoint:)]
    pub fn set_anchor_point(&mut self, val: cg::Point);

    #[objc::msg_send(isMultipleTouchEnabled)]
    pub fn is_multiple_touch_enabled(&self) -> bool;

    #[objc::msg_send(setMultipleTouchEnabled:)]
    pub fn set_multiple_touch_enabled(&mut self, val: bool);

    #[objc::msg_send(isExclusiveTouch)]
    pub fn is_exclusive_touch(&self) -> bool;

    #[objc::msg_send(setExclusiveTouch:)]
    pub fn set_exclusive_touch(&mut self, val: bool);

    // #[objc::msg_send(pointInside:withEvent:)]
    // pub fn point_inside_with_event(&self, val: cg::Point, event: Option<&ui::Event>);

    #[objc::msg_send(hitTest:withEvent:)]
    pub fn hit_test_with_event(
        &self,
        point: cg::Point,
        event: Option<&ui::Event>,
    ) -> Option<arc::R<ui::View>>;

    #[objc::msg_send(convertPoint:toView:)]
    pub fn convert_point_to_view(&self, val: cg::Point, to_view: Option<&ui::View>) -> cg::Point;

    #[objc::msg_send(convertPoint:fromView:)]
    pub fn convert_point_from_view(
        &self,
        val: cg::Point,
        from_view: Option<&ui::View>,
    ) -> cg::Point;

    #[objc::msg_send(convertRect:toView:)]
    pub fn convert_rect_to_view(&self, val: cg::Rect, to_view: Option<&ui::View>) -> cg::Rect;

    #[objc::msg_send(convertRect:fromView:)]
    pub fn convert_rect_from_view(&self, val: cg::Rect, from_view: Option<&ui::View>) -> cg::Rect;

    /// Default is YES. if set, subviews are adjusted according to their autoresizingMask if self.bounds changes
    #[objc::msg_send(autoresizesSubviews)]
    pub fn autoresizes_subviews(&self) -> bool;

    #[objc::msg_send(setAutoresizesSubviews:)]
    pub fn set_autoresizes_subviews(&mut self, val: bool);

    #[objc::msg_send(autoresizingMask)]
    pub fn autoresizing_mask(&self) -> ui::ViewAutoresizing;

    #[objc::msg_send(setAutoresizingMask:)]
    pub fn set_autoresizing_mask(&mut self, val: ui::ViewAutoresizing);

    #[objc::msg_send(sizeThatFits:)]
    pub fn size_that_fits(&self, size: cg::Size) -> cg::Size;

    #[objc::msg_send(intrinsicContentSize)]
    pub fn intrinsic_content_size(&self) -> cg::Size;

    #[objc::msg_send(invalidateIntrinsicContentSize)]
    pub fn invalidate_intrinsic_content_size(&mut self);

    #[objc::msg_send(sizeToFit)]
    pub fn size_to_fit(&mut self);
}

/// UIViewHierarchy
impl View {
    #[objc::msg_send(superview)]
    pub fn superview(&self) -> Option<arc::R<ui::View>>;

    #[objc::msg_send(subviews)]
    pub fn subviews(&self) -> arc::R<ns::Array<ui::View>>;

    #[objc::msg_send(window)]
    pub fn window(&self) -> Option<arc::R<ui::Window>>;

    #[objc::msg_send(traitOverrides)]
    #[objc::available(ios = 17.0, tvos = 17.0)]
    pub fn trait_overrides(&self) -> arc::R<ui::TraitOverrides>;

    #[objc::msg_send(updateTraitsIfNeeded)]
    #[objc::available(ios = 17.0, tvos = 17.0)]
    pub fn update_traits_if_needed(&self);

    /// UITraitEnvironment
    #[objc::msg_send(traitCollection)]
    pub fn trait_collection(&self) -> arc::R<ui::TraitCollection>;

    #[objc::msg_send(removeFromSuperview)]
    pub fn remove_from_superview(&self);

    #[objc::msg_send(insertSubview:atIndex:)]
    pub fn insert_subview(&self, view: &ui::View, at_index: ns::Integer);

    #[objc::msg_send(exchangeSubviewAtIndex:withSubviewAtIndex:)]
    pub fn exchange_subview_at_index(&self, index_a: ns::Integer, index_b: ns::Integer);

    #[objc::msg_send(addSubview:)]
    pub fn add_subview(&self, view: &ui::View);

    #[objc::msg_send(addGestureRecognizer:)]
    pub fn add_gesture_recognizer(&mut self, val: &ui::GestureRecognizer);

    #[objc::msg_send(removeGestureRecognizer:)]
    pub fn remove_gesture_recognizer(&mut self, val: &ui::GestureRecognizer);

    #[objc::msg_send(gestureRecognizers)]
    pub fn gesture_recognizers(&self) -> Option<arc::R<ns::Array<ui::GestureRecognizer>>>;

    #[objc::msg_send(insertSubview:belowSubview:)]
    pub fn insert_subview_below(&self, view: &ui::View, sibling_view: &ui::View);

    #[objc::msg_send(insertSubview:aboveSubview:)]
    pub fn insert_subview_above(&self, view: &ui::View, sibling_view: &ui::View);

    #[objc::msg_send(bringSubviewToFront:)]
    pub fn bring_subview_to_front(&self, view: &ui::View);

    #[objc::msg_send(sendSubviewToBack:)]
    pub fn send_subview_to_back(&self, view: &ui::View);

    #[objc::msg_send(didAddSubview:)]
    pub fn did_add_subview(&self, view: &ui::View);

    #[objc::msg_send(willRemoveSubview:)]
    pub fn will_remove_subview(&self, view: &ui::View);

    #[objc::msg_send(willMoveToSuperview:)]
    pub fn will_move_to_superview(&self, new_superview: Option<&ui::View>);

    #[objc::msg_send(didMoveToSuperview)]
    pub fn did_move_to_superview(&self);

    #[objc::msg_send(willMoveToWindow:)]
    pub fn will_move_to_window(&self, window: Option<&ui::Window>);

    #[objc::msg_send(didMoveToWindow)]
    pub fn did_move_to_window(&self);

    #[objc::msg_send(isDescendantOfView:)]
    pub fn is_descendant_of_view(&self, view: &ui::View) -> bool;

    #[objc::msg_send(tag)]
    pub fn tag(&self) -> ns::Integer;

    #[objc::msg_send(setTag:)]
    pub fn set_tag(&mut self, val: ns::Integer);

    #[objc::msg_send(viewWithTag:)]
    pub fn view_with_tag(&self, tag: ns::Integer) -> Option<arc::R<ui::View>>;

    #[objc::msg_send(setNeedsLayout)]
    pub fn set_needs_layout(&self);

    #[objc::msg_send(layoutIfNeeded)]
    pub fn layout_if_needed(&self);

    #[objc::msg_send(layoutSubviews)]
    pub fn layout_subviews(&self);

    #[objc::msg_send(layoutMargins)]
    pub fn layout_margins(&self) -> ui::EdgeInsets;

    #[objc::msg_send(directionalLayoutMargins)]
    #[objc::available(ios = 11.0, tvos = 11.0)]
    pub fn directional_layout_margins(&self) -> ui::DirectionalEdgeInsets;

    #[objc::msg_send(setDirectionalLayoutMargins:)]
    #[objc::available(ios = 11.0, tvos = 11.0)]
    pub fn set_directional_layout_margins(&mut self, val: ui::DirectionalEdgeInsets);

    #[objc::msg_send(preservesSuperviewLayoutMargins)]
    pub fn preserves_superview_layout_margins(&self) -> bool;

    #[objc::msg_send(setPreservesSuperviewLayoutMargins:)]
    pub fn set_preserves_superview_layout_margins(&self, val: bool);

    #[objc::msg_send(insetsLayoutMarginsFromSafeArea)]
    pub fn insets_layout_margins_from_safe_area(&self) -> bool;

    #[objc::msg_send(setInsetsLayoutMarginsFromSafeArea:)]
    pub fn set_insets_layout_margins_from_safe_area(&self, val: bool);

    #[objc::msg_send(layoutMarginsDidChange)]
    pub fn layout_margins_did_change(&self);

    #[objc::msg_send(safeAreaInsets)]
    pub fn safe_area_insets(&self) -> ui::EdgeInsets;

    #[objc::msg_send(safeAreaInsetsDidChange)]
    pub fn safe_area_insets_did_change(&self);
}

/// UIViewAnimationWithBlocks
#[cfg(feature = "blocks")]
impl View {
    #[objc::msg_send(animateWithDuration:delay:options:animations:completion:)]
    pub fn animate_with_duration_delay_opts_ch(
        duration: ns::TimeInterval,
        delay: ns::TimeInterval,
        opts: ViewAnimationOpts,
        animations: &mut blocks::NoEscBlock<fn()>,
        completion: Option<&mut blocks::EscBlock<fn(bool)>>,
    );

    #[objc::msg_send(animateWithDuration:animations:completion:)]
    pub fn animate_with_duration_ch(
        duration: ns::TimeInterval,
        animations: &mut blocks::NoEscBlock<fn()>,
        completion: Option<&mut blocks::EscBlock<fn(bool)>>,
    );

    #[objc::msg_send(animateWithDuration:animations:)]
    pub fn animate_with_duration_block(
        duration: ns::TimeInterval,
        animations: &mut blocks::NoEscBlock<fn()>,
    );

    /// Animates the changes made in `animations` over `duration` seconds.
    ///
    /// `animations` runs before this returns, so it may borrow.
    pub fn animate(duration: ns::TimeInterval, mut animations: impl FnMut()) {
        let mut animations = unsafe { blocks::NoEscBlock::stack0(&mut animations) };
        Self::animate_with_duration_block(duration, &mut animations);
    }

    /// Performs `animations` using a timing curve described by the motion of a spring.
    ///
    /// `damping_ratio`: 1 for no oscillation, closer to 0 for more oscillation.
    /// `velocity`: initial spring velocity, relative to the total animation distance per second.
    #[objc::msg_send(animateWithDuration:delay:usingSpringWithDamping:initialSpringVelocity:options:animations:completion:)]
    #[objc::available(ios = 7.0, tvos = 9.0)]
    pub fn animate_spring_ch(
        duration: ns::TimeInterval,
        delay: ns::TimeInterval,
        damping_ratio: cg::Float,
        velocity: cg::Float,
        opts: ViewAnimationOpts,
        animations: &mut blocks::NoEscBlock<fn()>,
        completion: Option<&mut blocks::EscBlock<fn(bool)>>,
    );

    /// See [`Self::animate_spring_ch`]. The completion receives whether the animation finished.
    #[objc::available(ios = 7.0, tvos = 9.0)]
    pub fn animate_spring(
        duration: ns::TimeInterval,
        delay: ns::TimeInterval,
        damping_ratio: cg::Float,
        velocity: cg::Float,
        opts: ViewAnimationOpts,
        mut animations: impl FnMut(),
        completion: Option<impl FnMut(bool) + 'static>,
    ) {
        let mut animations = unsafe { blocks::NoEscBlock::stack0(&mut animations) };
        let mut completion = completion.map(blocks::EscBlock::new1);
        Self::animate_spring_ch(
            duration,
            delay,
            damping_ratio,
            velocity,
            opts,
            &mut animations,
            completion.as_deref_mut(),
        );
    }

    #[objc::msg_send(transitionWithView:duration:options:animations:completion:)]
    pub fn transition_with_view_ch(
        view: &View,
        duration: ns::TimeInterval,
        opts: ViewAnimationOpts,
        animations: Option<&mut blocks::NoEscBlock<fn()>>,
        completion: Option<&mut blocks::EscBlock<fn(bool)>>,
    );

    /// Runs a `TRANSITION_*` option on `view` (a flip, curl or cross dissolve) while
    /// `animations` changes it.
    pub fn transition_with_view(
        view: &View,
        duration: ns::TimeInterval,
        opts: ViewAnimationOpts,
        mut animations: impl FnMut(),
        completion: Option<impl FnMut(bool) + 'static>,
    ) {
        let mut animations = unsafe { blocks::NoEscBlock::stack0(&mut animations) };
        let mut completion = completion.map(blocks::EscBlock::new1);
        Self::transition_with_view_ch(
            view,
            duration,
            opts,
            Some(&mut animations),
            completion.as_deref_mut(),
        );
    }
}

/// UIViewAnimation
#[cfg(feature = "blocks")]
impl View {
    #[objc::msg_send(performWithoutAnimation:)]
    pub fn perform_without_animation_block(actions: &mut blocks::NoEscBlock<fn()>);

    /// Applies the changes made in `actions` immediately, even inside an animation block.
    pub fn perform_without_animation(mut actions: impl FnMut()) {
        let mut actions = unsafe { blocks::NoEscBlock::stack0(&mut actions) };
        Self::perform_without_animation_block(&mut actions);
    }
}

define_opts!(
    #[doc(alias = "UIViewKeyframeAnimationOptions")]
    pub ViewKeyframeAnimationOpts(usize)
);

impl ViewKeyframeAnimationOpts {
    pub const LAYOUT_SUBVIEWS: Self = Self(ViewAnimationOpts::LAYOUT_SUBVIEWS.0);
    pub const ALLOW_USER_INTERACTION: Self = Self(ViewAnimationOpts::ALLOW_USER_INTERACTION.0);
    pub const BEGIN_FROM_CURRENT_STATE: Self = Self(ViewAnimationOpts::BEGIN_FROM_CURRENT_STATE.0);
    pub const REPEAT: Self = Self(ViewAnimationOpts::REPEAT.0);
    pub const AUTOREVERSE: Self = Self(ViewAnimationOpts::AUTOREVERSE.0);
    pub const OVERRIDE_INHERITED_DURATION: Self =
        Self(ViewAnimationOpts::OVERRIDE_INHERITED_DURATION.0);
    pub const OVERRIDE_INHERITED_OPTIONS: Self =
        Self(ViewAnimationOpts::OVERRIDE_INHERITED_OPTIONS.0);

    /// Default.
    pub const CALCULATION_MODE_LINEAR: Self = Self(0 << 10);
    pub const CALCULATION_MODE_DISCRETE: Self = Self(1 << 10);
    pub const CALCULATION_MODE_PACED: Self = Self(2 << 10);
    pub const CALCULATION_MODE_CUBIC: Self = Self(3 << 10);
    pub const CALCULATION_MODE_CUBIC_PACED: Self = Self(4 << 10);
}

/// UIViewKeyframeAnimations
#[cfg(feature = "blocks")]
impl View {
    #[objc::msg_send(animateKeyframesWithDuration:delay:options:animations:completion:)]
    pub fn animate_keyframes_ch(
        duration: ns::TimeInterval,
        delay: ns::TimeInterval,
        opts: ViewKeyframeAnimationOpts,
        animations: &mut blocks::NoEscBlock<fn()>,
        completion: Option<&mut blocks::EscBlock<fn(bool)>>,
    );

    /// Animates the keyframes added with [`Self::add_keyframe`] inside `animations`.
    pub fn animate_keyframes(
        duration: ns::TimeInterval,
        delay: ns::TimeInterval,
        opts: ViewKeyframeAnimationOpts,
        mut animations: impl FnMut(),
        completion: Option<impl FnMut(bool) + 'static>,
    ) {
        let mut animations = unsafe { blocks::NoEscBlock::stack0(&mut animations) };
        let mut completion = completion.map(blocks::EscBlock::new1);
        Self::animate_keyframes_ch(
            duration,
            delay,
            opts,
            &mut animations,
            completion.as_deref_mut(),
        );
    }

    #[objc::msg_send(addKeyframeWithRelativeStartTime:relativeDuration:animations:)]
    pub fn add_keyframe_block(start: f64, duration: f64, animations: &mut blocks::NoEscBlock<fn()>);

    /// Adds a keyframe inside [`Self::animate_keyframes`]. `start` and `duration` are
    /// fractions (0 to 1) of the whole keyframe animation.
    pub fn add_keyframe(start: f64, duration: f64, mut animations: impl FnMut()) {
        let mut animations = unsafe { blocks::NoEscBlock::stack0(&mut animations) };
        Self::add_keyframe_block(start, duration, &mut animations);
    }
}

/// Auto Layout
impl View {
    /// Whether the view's autoresizing mask is turned into constraints. Default is
    /// true; turn it off for views placed with constraints.
    #[objc::msg_send(translatesAutoresizingMaskIntoConstraints)]
    pub fn translates_autoresizing_mask_into_constraints(&self) -> bool;

    #[objc::msg_send(setTranslatesAutoresizingMaskIntoConstraints:)]
    pub fn set_translates_autoresizing_mask_into_constraints(&mut self, val: bool);

    /// The size closest to `target` that satisfies the view's constraints.
    #[objc::msg_send(systemLayoutSizeFittingSize:)]
    pub fn sys_layout_size_fitting(&self, target: cg::Size) -> cg::Size;

    /// The size closest to `target` that satisfies the view's constraints, a dimension held
    /// to `target` as firmly as its priority says: `REQUIRED` keeps it, `FITTING_SIZE_LEVEL`
    /// lets it shrink to fit.
    #[objc::msg_send(systemLayoutSizeFittingSize:withHorizontalFittingPriority:verticalFittingPriority:)]
    pub fn sys_layout_size_fitting_with_priorities(
        &self,
        target: cg::Size,
        horizontal: ns::LayoutPriority,
        vertical: ns::LayoutPriority,
    ) -> cg::Size;

    #[objc::msg_send(safeAreaLayoutGuide)]
    #[objc::available(ios = 11.0, tvos = 11.0)]
    pub fn safe_area_layout_guide(&self) -> arc::R<ui::LayoutGuide>;

    #[objc::msg_send(readableContentGuide)]
    #[objc::available(ios = 9.0, tvos = 9.0)]
    pub fn readable_content_guide(&self) -> arc::R<ui::LayoutGuide>;

    #[objc::msg_send(layoutMarginsGuide)]
    #[objc::available(ios = 9.0, tvos = 9.0)]
    pub fn layout_margins_guide(&self) -> arc::R<ui::LayoutGuide>;

    /// Follows the keyboard: its top is the keyboard's top, or the safe area's bottom with
    /// the keyboard away.
    #[objc::msg_send(keyboardLayoutGuide)]
    #[objc::available(ios = 15.0)]
    pub fn keyboard_layout_guide(&self) -> arc::R<ui::LayoutGuide>;

    #[objc::msg_send(layoutGuideForLayoutRegion:)]
    #[objc::available(ios = 26.0, tvos = 26.0, visionos = 26.0)]
    pub fn layout_guide_for_layout_region(
        &self,
        region: &ui::ViewLayoutRegion,
    ) -> arc::R<ui::LayoutGuide>;

    #[objc::msg_send(edgeInsetsForLayoutRegion:)]
    #[objc::available(ios = 26.0, tvos = 26.0, visionos = 26.0)]
    pub fn edge_insets_for_layout_region(&self, region: &ui::ViewLayoutRegion) -> ui::EdgeInsets;

    #[objc::msg_send(directionalEdgeInsetsForLayoutRegion:)]
    #[objc::available(ios = 26.0, tvos = 26.0, visionos = 26.0)]
    pub fn directional_edge_insets_for_layout_region(
        &self,
        region: &ui::ViewLayoutRegion,
    ) -> ui::DirectionalEdgeInsets;

    #[objc::msg_send(addLayoutGuide:)]
    #[objc::available(ios = 9.0, tvos = 9.0)]
    pub fn add_layout_guide(&mut self, guide: &ui::LayoutGuide);

    #[objc::msg_send(removeLayoutGuide:)]
    #[objc::available(ios = 9.0, tvos = 9.0)]
    pub fn remove_layout_guide(&mut self, guide: &ui::LayoutGuide);

    #[objc::msg_send(layoutGuides)]
    #[objc::available(ios = 9.0, tvos = 9.0)]
    pub fn layout_guides(&self) -> arc::R<ns::Array<ui::LayoutGuide>>;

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

impl ns::KvObserverRegistration for View {}

#[objc::protocol(UICoordinateSpace)]
pub trait CoordinateSpace: objc::Obj {
    #[objc::msg_send(convertPoint:toCoordinateSpace:)]
    fn _convert_point_to_coordinate_space(
        &self,
        point: cg::Point,
        space: &AnyCoordinateSpace,
    ) -> cg::Point;

    #[inline]
    fn convert_point_to_coordinate_space(
        &self,
        point: cg::Point,
        space: &impl CoordinateSpace,
    ) -> cg::Point {
        self._convert_point_to_coordinate_space(point, AnyCoordinateSpace::new(space))
    }

    #[objc::msg_send(convertPoint:fromCoordinateSpace:)]
    fn _convert_point_from_coordinate_space(
        &self,
        point: cg::Point,
        to: &AnyCoordinateSpace,
    ) -> cg::Point;

    #[inline]
    fn convert_point_from_coordinate_space(
        &self,
        point: cg::Point,
        space: &impl CoordinateSpace,
    ) -> cg::Point {
        self._convert_point_from_coordinate_space(point, AnyCoordinateSpace::new(space))
    }

    #[objc::msg_send(convertRect:toCoordinateSpace:)]
    fn _convert_rect_to_coordinate_space(
        &self,
        rect: cg::Rect,
        space: &AnyCoordinateSpace,
    ) -> cg::Rect;

    fn convert_rect_to_coordinate_space(
        &self,
        rect: cg::Rect,
        space: &impl CoordinateSpace,
    ) -> cg::Rect {
        self._convert_rect_to_coordinate_space(rect, AnyCoordinateSpace::new(space))
    }

    #[objc::msg_send(convertRect:fromCoordinateSpace:)]
    fn _convert_rect_from_coordinate_space(
        &self,
        rect: cg::Rect,
        to: &AnyCoordinateSpace,
    ) -> cg::Rect;

    fn convert_rect_from_coordinate_space(
        &self,
        rect: cg::Rect,
        space: &impl CoordinateSpace,
    ) -> cg::Rect {
        self._convert_rect_from_coordinate_space(rect, AnyCoordinateSpace::new(space))
    }

    #[objc::msg_send(bounds)]
    fn bounds(&self) -> cg::Rect;
}

define_obj_type!(
    pub AnyCoordinateSpace(ns::Id)
);

impl CoordinateSpace for AnyCoordinateSpace {}
impl CoordinateSpace for View {}

impl AnyCoordinateSpace {
    #[inline]
    pub const fn new(other: &impl CoordinateSpace) -> &Self {
        unsafe { std::mem::transmute(other) }
    }
}

impl View {
    #[objc::init(initWithFrame:)]
    pub fn init_with_frame(self, frame: cg::Rect) -> arc::R<View>;

    pub fn with_frame(frame: cg::Rect) -> arc::R<Self> {
        Self::alloc().init_with_frame(frame)
    }
}
