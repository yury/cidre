//! SF Symbols' effects and content transitions (the Symbols framework), as image views of
//! AppKit and UIKit take them.

use crate::{arc, define_obj_type, ns, objc};

define_obj_type!(
    /// How an effect runs: how often it repeats, and how fast.
    #[doc(alias = "NSSymbolEffectOptions")]
    pub SymbolEffectOpts(ns::Id),
    sym NSSymbolEffectOptions
);

impl SymbolEffectOpts {
    /// The effect's own defaults.
    #[objc::msg_send(options)]
    pub fn opts() -> arc::R<Self>;

    /// Repeats until the effect is removed.
    #[objc::msg_send(optionsWithRepeating)]
    pub fn with_repeating() -> arc::R<Self>;

    /// Runs once.
    #[objc::msg_send(optionsWithNonRepeating)]
    pub fn with_non_repeating() -> arc::R<Self>;

    #[objc::msg_send(optionsWithRepeatCount:)]
    pub fn with_repeat_count(count: ns::Integer) -> arc::R<Self>;

    /// `speed` multiplies the effect's own: 2 runs it twice as fast.
    #[objc::msg_send(optionsWithSpeed:)]
    pub fn with_speed(speed: f64) -> arc::R<Self>;

    #[objc::msg_send(optionsWithRepeating)]
    pub fn repeating(&self) -> arc::R<Self>;

    #[objc::msg_send(optionsWithNonRepeating)]
    pub fn non_repeating(&self) -> arc::R<Self>;

    #[objc::msg_send(optionsWithRepeatCount:)]
    pub fn repeat_count(&self, count: ns::Integer) -> arc::R<Self>;

    #[objc::msg_send(optionsWithSpeed:)]
    pub fn speed(&self, speed: f64) -> arc::R<Self>;
}

define_obj_type!(
    /// An effect a symbol image plays: one of the kinds below.
    #[doc(alias = "NSSymbolEffect")]
    pub SymbolEffect(ns::Id),
    sym NSSymbolEffect
);

/// The scope every effect can be given: its layers one after another, or the symbol whole.
macro_rules! scoped {
    ($name:ident) => {
        impl $name {
            /// Layer by layer.
            #[objc::msg_send(effectWithByLayer)]
            pub fn by_layer(&self) -> arc::R<Self>;

            /// The symbol as one.
            #[objc::msg_send(effectWithWholeSymbol)]
            pub fn whole_symbol(&self) -> arc::R<Self>;
        }
    };
}

define_obj_type!(
    /// A brief scale up and back (or down and back): something happened.
    #[doc(alias = "NSSymbolBounceEffect")]
    pub SymbolBounceEffect(SymbolEffect),
    sym NSSymbolBounceEffect
);

impl SymbolBounceEffect {
    #[objc::msg_send(effect)]
    pub fn effect() -> arc::R<Self>;

    #[objc::msg_send(bounceUpEffect)]
    pub fn up() -> arc::R<Self>;

    #[objc::msg_send(bounceDownEffect)]
    pub fn down() -> arc::R<Self>;
}
scoped!(SymbolBounceEffect);

define_obj_type!(
    /// Opacity going down and back: something is going on.
    #[doc(alias = "NSSymbolPulseEffect")]
    pub SymbolPulseEffect(SymbolEffect),
    sym NSSymbolPulseEffect
);

impl SymbolPulseEffect {
    #[objc::msg_send(effect)]
    pub fn effect() -> arc::R<Self>;
}
scoped!(SymbolPulseEffect);

define_obj_type!(
    /// The symbol's layers lit in turn, by their variable value order.
    #[doc(alias = "NSSymbolVariableColorEffect")]
    pub SymbolVariableColorEffect(SymbolEffect),
    sym NSSymbolVariableColorEffect
);

impl SymbolVariableColorEffect {
    #[objc::msg_send(effect)]
    pub fn effect() -> arc::R<Self>;

    /// Each layer stays lit as the next one lights.
    #[objc::msg_send(effectWithCumulative)]
    pub fn cumulative(&self) -> arc::R<Self>;

    /// One layer lit at a time.
    #[objc::msg_send(effectWithIterative)]
    pub fn iterative(&self) -> arc::R<Self>;

    #[objc::msg_send(effectWithReversing)]
    pub fn reversing(&self) -> arc::R<Self>;

    #[objc::msg_send(effectWithNonReversing)]
    pub fn non_reversing(&self) -> arc::R<Self>;

    #[objc::msg_send(effectWithHideInactiveLayers)]
    pub fn hide_inactive_layers(&self) -> arc::R<Self>;

    #[objc::msg_send(effectWithDimInactiveLayers)]
    pub fn dim_inactive_layers(&self) -> arc::R<Self>;
}

define_obj_type!(
    /// The symbol held larger or smaller while the effect is on it.
    #[doc(alias = "NSSymbolScaleEffect")]
    pub SymbolScaleEffect(SymbolEffect),
    sym NSSymbolScaleEffect
);

impl SymbolScaleEffect {
    #[objc::msg_send(effect)]
    pub fn effect() -> arc::R<Self>;

    #[objc::msg_send(scaleUpEffect)]
    pub fn up() -> arc::R<Self>;

    #[objc::msg_send(scaleDownEffect)]
    pub fn down() -> arc::R<Self>;
}
scoped!(SymbolScaleEffect);

define_obj_type!(
    /// The symbol coming into view.
    #[doc(alias = "NSSymbolAppearEffect")]
    pub SymbolAppearEffect(SymbolEffect),
    sym NSSymbolAppearEffect
);

impl SymbolAppearEffect {
    #[objc::msg_send(effect)]
    pub fn effect() -> arc::R<Self>;

    #[objc::msg_send(appearUpEffect)]
    pub fn up() -> arc::R<Self>;

    #[objc::msg_send(appearDownEffect)]
    pub fn down() -> arc::R<Self>;
}
scoped!(SymbolAppearEffect);

define_obj_type!(
    /// The symbol going out of view.
    #[doc(alias = "NSSymbolDisappearEffect")]
    pub SymbolDisappearEffect(SymbolEffect),
    sym NSSymbolDisappearEffect
);

impl SymbolDisappearEffect {
    #[objc::msg_send(effect)]
    pub fn effect() -> arc::R<Self>;

    #[objc::msg_send(disappearUpEffect)]
    pub fn up() -> arc::R<Self>;

    #[objc::msg_send(disappearDownEffect)]
    pub fn down() -> arc::R<Self>;
}
scoped!(SymbolDisappearEffect);

define_obj_type!(
    /// A shake about the symbol's place.
    #[doc(alias = "NSSymbolWiggleEffect")]
    pub SymbolWiggleEffect(SymbolEffect),
    sym NSSymbolWiggleEffect
);

impl SymbolWiggleEffect {
    #[objc::msg_send(effect)]
    #[objc::available(macos = 15.0, ios = 18.0, tvos = 18.0, watchos = 11.0, visionos = 2.0)]
    pub fn effect() -> arc::R<Self>;
}
scoped!(SymbolWiggleEffect);

define_obj_type!(
    /// The symbol, or the layers drawn for it, turning.
    #[doc(alias = "NSSymbolRotateEffect")]
    pub SymbolRotateEffect(SymbolEffect),
    sym NSSymbolRotateEffect
);

impl SymbolRotateEffect {
    #[objc::msg_send(effect)]
    #[objc::available(macos = 15.0, ios = 18.0, tvos = 18.0, watchos = 11.0, visionos = 2.0)]
    pub fn effect() -> arc::R<Self>;

    #[objc::msg_send(rotateClockwiseEffect)]
    #[objc::available(macos = 15.0, ios = 18.0, tvos = 18.0, watchos = 11.0, visionos = 2.0)]
    pub fn clockwise() -> arc::R<Self>;

    #[objc::msg_send(rotateCounterClockwiseEffect)]
    #[objc::available(macos = 15.0, ios = 18.0, tvos = 18.0, watchos = 11.0, visionos = 2.0)]
    pub fn counter_clockwise() -> arc::R<Self>;
}
scoped!(SymbolRotateEffect);

define_obj_type!(
    /// A slow swell and back, opacity with it.
    #[doc(alias = "NSSymbolBreatheEffect")]
    pub SymbolBreatheEffect(SymbolEffect),
    sym NSSymbolBreatheEffect
);

impl SymbolBreatheEffect {
    #[objc::msg_send(effect)]
    #[objc::available(macos = 15.0, ios = 18.0, tvos = 18.0, watchos = 11.0, visionos = 2.0)]
    pub fn effect() -> arc::R<Self>;

    #[objc::msg_send(breathePlainEffect)]
    #[objc::available(macos = 15.0, ios = 18.0, tvos = 18.0, watchos = 11.0, visionos = 2.0)]
    pub fn plain() -> arc::R<Self>;

    #[objc::msg_send(breathePulseEffect)]
    #[objc::available(macos = 15.0, ios = 18.0, tvos = 18.0, watchos = 11.0, visionos = 2.0)]
    pub fn pulse() -> arc::R<Self>;
}
scoped!(SymbolBreatheEffect);

define_obj_type!(
    /// How one symbol image gives way to another.
    #[doc(alias = "NSSymbolContentTransition")]
    pub SymbolContentTransition(ns::Id),
    sym NSSymbolContentTransition
);

define_obj_type!(
    /// The old symbol goes as the new one comes, each layer in turn.
    #[doc(alias = "NSSymbolReplaceContentTransition")]
    pub SymbolReplaceContentTransition(SymbolContentTransition),
    sym NSSymbolReplaceContentTransition
);

impl SymbolReplaceContentTransition {
    #[objc::msg_send(transition)]
    pub fn transition() -> arc::R<Self>;

    #[objc::msg_send(replaceDownUpTransition)]
    pub fn down_up() -> arc::R<Self>;

    #[objc::msg_send(replaceUpUpTransition)]
    pub fn up_up() -> arc::R<Self>;

    #[objc::msg_send(replaceOffUpTransition)]
    pub fn off_up() -> arc::R<Self>;

    #[objc::msg_send(transitionWithByLayer)]
    pub fn by_layer(&self) -> arc::R<Self>;

    #[objc::msg_send(transitionWithWholeSymbol)]
    pub fn whole_symbol(&self) -> arc::R<Self>;
}

#[link(name = "Symbols", kind = "framework")]
unsafe extern "C" {}

#[cfg(test)]
mod tests {
    use crate::ns;

    #[test]
    fn basics() {
        let _bounce = ns::SymbolBounceEffect::up().by_layer();
        let _pulse = ns::SymbolPulseEffect::effect().whole_symbol();
        let _color = ns::SymbolVariableColorEffect::effect()
            .iterative()
            .reversing();
        let _scale = ns::SymbolScaleEffect::down();
        let _appear = ns::SymbolAppearEffect::up();
        let _disappear = ns::SymbolDisappearEffect::down();
        let _wiggle = ns::SymbolWiggleEffect::effect();
        let _rotate = ns::SymbolRotateEffect::clockwise();
        let _breathe = ns::SymbolBreatheEffect::pulse();
        let _replace = ns::SymbolReplaceContentTransition::down_up().by_layer();
        let _opts = ns::SymbolEffectOpts::with_repeat_count(2).speed(1.5);
    }
}
