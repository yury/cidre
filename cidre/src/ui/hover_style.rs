use crate::{arc, cg, define_obj_type, ns, objc, ui};

define_obj_type!(
    /// An outline resolved against the view it is used for.
    #[doc(alias = "UIShape")]
    pub Shape(ns::Id),
    sym UIShape
);

impl Shape {
    /// The view's bounds.
    #[objc::msg_send(rectShape)]
    pub fn rect() -> arc::R<Self>;

    /// The view's bounds, its corners rounded by half its shorter edge.
    #[objc::msg_send(capsuleShape)]
    pub fn capsule() -> arc::R<Self>;

    /// A circle half the view's shorter edge in radius.
    #[objc::msg_send(circleShape)]
    pub fn circle() -> arc::R<Self>;

    #[objc::msg_send(rectShapeWithCornerRadius:)]
    pub fn rect_with_corner_radius(radius: cg::Float) -> arc::R<Self>;
}

define_obj_type!(
    /// What hovering does to a view: one of the kinds below.
    #[doc(alias = "UIHoverEffect")]
    pub HoverEffect(ns::Id)
);

define_obj_type!(
    /// The system's choice for the view.
    #[doc(alias = "UIHoverAutomaticEffect")]
    pub HoverAutomaticEffect(HoverEffect),
    sym UIHoverAutomaticEffect
);

impl HoverAutomaticEffect {
    #[objc::msg_send(effect)]
    pub fn effect() -> arc::R<Self>;
}

define_obj_type!(
    /// A highlight in the style's shape: on an iPad the pointer becomes it, behind the view.
    #[doc(alias = "UIHoverHighlightEffect")]
    pub HoverHighlightEffect(HoverEffect),
    sym UIHoverHighlightEffect
);

impl HoverHighlightEffect {
    #[objc::msg_send(effect)]
    pub fn effect() -> arc::R<Self>;
}

define_obj_type!(
    /// The view lifts with a shadow, the pointer going under it.
    #[doc(alias = "UIHoverLiftEffect")]
    pub HoverLiftEffect(HoverEffect),
    sym UIHoverLiftEffect
);

impl HoverLiftEffect {
    #[objc::msg_send(effect)]
    pub fn effect() -> arc::R<Self>;
}

define_obj_type!(
    /// How a view answers hovering: an effect and the shape it shows in. On an iPad this is
    /// what the pointer does over the view.
    #[doc(alias = "UIHoverStyle")]
    pub HoverStyle(ns::Id),
    sym UIHoverStyle
);

impl HoverStyle {
    /// `shape` `None` leaves the shape to the system, by the view.
    #[objc::msg_send(styleWithEffect:shape:)]
    pub fn with_effect_shape(effect: &HoverEffect, shape: Option<&Shape>) -> arc::R<Self>;

    /// The system's effect in `shape`.
    #[objc::msg_send(styleWithShape:)]
    pub fn with_shape(shape: Option<&Shape>) -> arc::R<Self>;

    /// The system's effect and shape.
    #[objc::msg_send(automaticStyle)]
    pub fn automatic() -> arc::R<Self>;

    #[objc::msg_send(effect)]
    pub fn effect(&self) -> arc::R<HoverEffect>;

    #[objc::msg_send(setEffect:)]
    pub fn set_effect(&mut self, val: &HoverEffect);

    #[objc::msg_send(shape)]
    pub fn shape(&self) -> Option<arc::R<Shape>>;

    #[objc::msg_send(setShape:)]
    pub fn set_shape(&mut self, val: Option<&Shape>);

    /// Off for a while without taking the style from its view.
    #[objc::msg_send(isEnabled)]
    pub fn is_enabled(&self) -> bool;

    #[objc::msg_send(setEnabled:)]
    pub fn set_enabled(&mut self, val: bool);
}

/// UIHoverStyle
impl ui::View {
    /// What hovering (an iPad's pointer) does over the view; `None`, the default for most
    /// views, is nothing.
    #[objc::msg_send(hoverStyle)]
    #[objc::available(ios = 17.0, visionos = 1.0)]
    pub fn hover_style(&self) -> Option<arc::R<HoverStyle>>;

    #[objc::msg_send(setHoverStyle:)]
    #[objc::available(ios = 17.0, visionos = 1.0)]
    pub fn set_hover_style(&mut self, val: Option<&HoverStyle>);
}
