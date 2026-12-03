use crate::{arc, cg, define_obj_type, ns, objc, ui};

define_obj_type!(
    /// The part of a view the pointer reacts to.
    #[doc(alias = "UIPointerRegion")]
    pub PointerRegion(ns::Id),
    sym UIPointerRegion
);

impl PointerRegion {
    /// `rect` in the interaction's view's coordinates; `id` tells regions apart.
    #[objc::msg_send(regionWithRect:identifier:)]
    pub fn with_rect_id(rect: cg::Rect, id: Option<&ns::Id>) -> arc::R<Self>;

    #[objc::msg_send(rect)]
    pub fn rect(&self) -> cg::Rect;

    #[objc::msg_send(identifier)]
    pub fn id(&self) -> Option<arc::R<ns::Id>>;
}

define_obj_type!(
    /// Where the pointer is, as the delegate is asked for the region there.
    #[doc(alias = "UIPointerRegionRequest")]
    pub PointerRegionRequest(ns::Id)
);

impl PointerRegionRequest {
    /// In the interaction's view's coordinates.
    #[objc::msg_send(location)]
    pub fn location(&self) -> cg::Point;

    #[objc::msg_send(modifiers)]
    pub fn modifiers(&self) -> ui::KeyModFlags;
}

/// Where an accessory sits about the pointer: `offset` points from its centre, `angle`
/// radians clockwise from the top.
#[doc(alias = "UIPointerAccessoryPosition")]
#[derive(Debug, Copy, Clone, PartialEq)]
#[repr(C)]
pub struct PointerAccessoryPosition {
    pub offset: cg::Float,
    pub angle: cg::Float,
}

define_obj_type!(
    /// A small shape beside the pointer: an arrow says which way a drag from here goes.
    #[doc(alias = "UIPointerAccessory")]
    pub PointerAccessory(ns::Id),
    sym UIPointerAccessory
);

impl PointerAccessory {
    /// An arrow at `position`, pointing away from the pointer.
    #[objc::msg_send(arrowAccessoryWithPosition:)]
    pub fn arrow(position: PointerAccessoryPosition) -> arc::R<Self>;

    #[objc::msg_send(position)]
    pub fn position(&self) -> PointerAccessoryPosition;
}

define_obj_type!(
    /// What the pointer does to the view under it: one of the kinds below.
    #[doc(alias = "UIPointerEffect")]
    pub PointerEffect(ns::Id),
    sym UIPointerEffect
);

impl PointerEffect {
    /// The system's choice for `preview`'s view.
    #[objc::msg_send(effectWithPreview:)]
    pub fn with_preview(preview: &ui::TargetedPreview) -> arc::R<Self>;

    #[objc::msg_send(preview)]
    pub fn preview(&self) -> arc::R<ui::TargetedPreview>;
}

define_obj_type!(
    /// The pointer becomes a highlight behind the view, which moves a little with it: for
    /// small controls on a clear background.
    #[doc(alias = "UIPointerHighlightEffect")]
    pub PointerHighlightEffect(PointerEffect),
    sym UIPointerHighlightEffect
);

impl PointerHighlightEffect {
    #[objc::msg_send(effectWithPreview:)]
    pub fn with_preview(preview: &ui::TargetedPreview) -> arc::R<Self>;
}

define_obj_type!(
    /// The pointer goes under the view, which lifts with a shadow: for larger controls with
    /// a fill of their own.
    #[doc(alias = "UIPointerLiftEffect")]
    pub PointerLiftEffect(PointerEffect),
    sym UIPointerLiftEffect
);

impl PointerLiftEffect {
    #[objc::msg_send(effectWithPreview:)]
    pub fn with_preview(preview: &ui::TargetedPreview) -> arc::R<Self>;
}

define_obj_type!(
    /// The pointer stays itself over the view, which may tint, scale and take a shadow.
    #[doc(alias = "UIPointerHoverEffect")]
    pub PointerHoverEffect(PointerEffect),
    sym UIPointerHoverEffect
);

impl PointerHoverEffect {
    #[objc::msg_send(effectWithPreview:)]
    pub fn with_preview(preview: &ui::TargetedPreview) -> arc::R<Self>;

    #[objc::msg_send(prefersShadow)]
    pub fn prefers_shadow(&self) -> bool;

    #[objc::msg_send(setPrefersShadow:)]
    pub fn set_prefers_shadow(&mut self, val: bool);

    #[objc::msg_send(prefersScaledContent)]
    pub fn prefers_scaled_content(&self) -> bool;

    #[objc::msg_send(setPrefersScaledContent:)]
    pub fn set_prefers_scaled_content(&mut self, val: bool);
}

define_obj_type!(
    /// The pointer's outline.
    #[doc(alias = "UIPointerShape")]
    pub PointerShape(ns::Id),
    sym UIPointerShape
);

impl PointerShape {
    /// `rect` in the effect's preview's container's coordinates, with the system's corners.
    #[objc::msg_send(shapeWithRoundedRect:)]
    pub fn with_rounded_rect(rect: cg::Rect) -> arc::R<Self>;

    #[objc::msg_send(shapeWithRoundedRect:cornerRadius:)]
    pub fn with_rounded_rect_corner_radius(rect: cg::Rect, radius: cg::Float) -> arc::R<Self>;

    /// A text beam `length` long.
    #[objc::msg_send(beamWithPreferredLength:axis:)]
    pub fn beam_with_preferred_len_axis(length: cg::Float, axis: ui::Axis) -> arc::R<Self>;
}

define_obj_type!(
    /// How the pointer looks and what it does to the view in a region.
    #[doc(alias = "UIPointerStyle")]
    pub PointerStyle(ns::Id),
    sym UIPointerStyle
);

impl PointerStyle {
    /// `shape` `None` takes the effect's view's own outline.
    #[objc::msg_send(styleWithEffect:shape:)]
    pub fn with_effect_shape(effect: &PointerEffect, shape: Option<&PointerShape>) -> arc::R<Self>;

    /// The pointer alone in `shape`, the view untouched; `axes` it snaps to the region along.
    #[objc::msg_send(styleWithShape:constrainedAxes:)]
    pub fn with_shape_constrained_axes(shape: &PointerShape, axes: ui::Axis) -> arc::R<Self>;

    #[objc::msg_send(accessories)]
    pub fn accessories(&self) -> arc::R<ns::Array<PointerAccessory>>;

    /// Up to four, shown about the pointer in this style.
    #[objc::msg_send(setAccessories:)]
    pub fn set_accessories(&mut self, val: &ns::Array<PointerAccessory>);

    #[objc::msg_send(hiddenPointerStyle)]
    pub fn hidden() -> arc::R<Self>;

    /// The system's pointer, as outside any region.
    #[objc::msg_send(systemPointerStyle)]
    #[objc::available(ios = 15.0, visionos = 1.0)]
    pub fn system() -> arc::R<Self>;
}

define_obj_type!(
    /// Lets a view say how the pointer behaves over it: its delegate gives the regions and
    /// their styles.
    #[doc(alias = "UIPointerInteraction")]
    pub PointerInteraction(ns::Id),
    sym UIPointerInteraction
);

impl ui::Interaction for PointerInteraction {}

impl arc::A<PointerInteraction> {
    #[objc::msg_send(initWithDelegate:)]
    pub fn init_with_delegate<D: PointerInteractionDelegate>(
        self,
        delegate: Option<&D>,
    ) -> arc::R<PointerInteraction>;
}

impl PointerInteraction {
    /// The interaction, `delegate` held weakly.
    pub fn with_delegate<D: PointerInteractionDelegate>(delegate: &D) -> arc::R<Self> {
        Self::alloc().init_with_delegate(Some(delegate))
    }

    #[objc::msg_send(isEnabled)]
    pub fn is_enabled(&self) -> bool;

    #[objc::msg_send(setEnabled:)]
    pub fn set_enabled(&mut self, val: bool);

    /// Asks the delegate for the region and style again: what they depend on changed.
    #[objc::msg_send(invalidate)]
    pub fn invalidate(&mut self);
}

#[objc::protocol(UIPointerInteractionDelegate)]
pub trait PointerInteractionDelegate: objc::Obj {
    /// The region under the pointer as it moves over the view: `default_region` is the
    /// whole view, `None` leaves the pointer alone there.
    #[objc::optional]
    #[objc::msg_send(pointerInteraction:regionForRequest:defaultRegion:)]
    fn pointer_interaction_region_for_request(
        &mut self,
        interaction: &mut PointerInteraction,
        request: &PointerRegionRequest,
        default_region: &PointerRegion,
    ) -> Option<arc::R<PointerRegion>>;

    /// The style for `region`; `None` leaves the system's pointer.
    #[objc::optional]
    #[objc::msg_send(pointerInteraction:styleForRegion:)]
    fn pointer_interaction_style_for_region(
        &mut self,
        interaction: &mut PointerInteraction,
        region: &PointerRegion,
    ) -> Option<arc::R<PointerStyle>>;
}

define_obj_type!(
    pub AnyPointerInteractionDelegate(ns::Id)
);

impl PointerInteractionDelegate for AnyPointerInteractionDelegate {}
