use crate::{arc, cg, define_obj_type, ns, objc, ui};

define_obj_type!(
    #[doc(alias = "UIImageView")]
    pub ImageView(ui::View),
    sym UIImageView
);

impl arc::A<ImageView> {
    #[objc::msg_send(initWithImage:)]
    pub fn init_with_image(self, image: Option<&ui::Image>) -> arc::R<ImageView>;

    #[objc::msg_send(initWithFrame:)]
    pub fn init_with_frame(self, frame: cg::Rect) -> arc::R<ImageView>;
}

impl ImageView {
    #[inline]
    pub fn with_image(image: Option<&ui::Image>) -> arc::R<Self> {
        Self::alloc().init_with_image(image)
    }

    #[inline]
    pub fn with_frame(frame: cg::Rect) -> arc::R<Self> {
        Self::alloc().init_with_frame(frame)
    }

    #[objc::msg_send(image)]
    pub fn image(&self) -> Option<arc::R<ui::Image>>;

    #[objc::msg_send(setImage:)]
    pub fn set_image(&mut self, val: Option<&ui::Image>);

    #[objc::msg_send(preferredSymbolConfiguration)]
    pub fn preferred_symbol_cfg(&self) -> Option<arc::R<ui::ImageSymbolCfg>>;

    #[objc::msg_send(setPreferredSymbolConfiguration:)]
    pub fn set_preferred_symbol_cfg(&mut self, val: Option<&ui::ImageSymbolCfg>);
}

#[cfg(test)]
mod tests {
    use crate::ui;

    #[test]
    fn basics() {
        let image = ui::Image::with_sys_name(crate::ns::str!(c"power"));
        let mut view = ui::ImageView::with_image(image.as_deref());
        assert!(view.image().is_some());
        view.set_image(None);
        assert!(view.image().is_none());
    }
}

/// Symbol effects
impl ImageView {
    /// Plays `effect` on the view's symbol image. An indefinite one (a pulse, a scale) stays
    /// until removed.
    #[objc::msg_send(addSymbolEffect:)]
    #[objc::available(ios = 17.0, tvos = 17.0, visionos = 1.0)]
    pub fn add_symbol_effect(&mut self, effect: &ns::SymbolEffect);

    #[objc::msg_send(addSymbolEffect:options:)]
    #[objc::available(ios = 17.0, tvos = 17.0, visionos = 1.0)]
    pub fn add_symbol_effect_opts(
        &mut self,
        effect: &ns::SymbolEffect,
        opts: &ns::SymbolEffectOpts,
    );

    #[objc::msg_send(addSymbolEffect:options:animated:)]
    #[objc::available(ios = 17.0, tvos = 17.0, visionos = 1.0)]
    pub fn add_symbol_effect_opts_animated(
        &mut self,
        effect: &ns::SymbolEffect,
        opts: &ns::SymbolEffectOpts,
        animated: bool,
    );

    /// Removes the effects of `effect`'s kind.
    #[objc::msg_send(removeSymbolEffectOfType:)]
    #[objc::available(ios = 17.0, tvos = 17.0, visionos = 1.0)]
    pub fn remove_symbol_effect_of_type(&mut self, effect: &ns::SymbolEffect);

    #[objc::msg_send(removeAllSymbolEffects)]
    #[objc::available(ios = 17.0, tvos = 17.0, visionos = 1.0)]
    pub fn remove_all_symbol_effects(&mut self);

    /// Sets the symbol image, the old one giving way by `transition`.
    #[objc::msg_send(setSymbolImage:withContentTransition:)]
    #[objc::available(ios = 17.0, tvos = 17.0, visionos = 1.0)]
    pub fn set_symbol_image_with_transition(
        &mut self,
        image: &ui::Image,
        transition: &ns::SymbolContentTransition,
    );
}
