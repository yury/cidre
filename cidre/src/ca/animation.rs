use crate::{arc, ca, define_obj_type, ns, objc};

define_obj_type!(
    #[doc(alias = "CAMediaTimingFillMode")]
    pub FillMode(ns::String)
);

impl FillMode {
    #[doc(alias = "kCAFillModeForwards")]
    pub fn forwards() -> &'static Self {
        unsafe { kCAFillModeForwards }
    }

    #[doc(alias = "kCAFillModeBackwards")]
    pub fn backwards() -> &'static Self {
        unsafe { kCAFillModeBackwards }
    }

    #[doc(alias = "kCAFillModeBoth")]
    pub fn both() -> &'static Self {
        unsafe { kCAFillModeBoth }
    }

    #[doc(alias = "kCAFillModeRemoved")]
    pub fn removed() -> &'static Self {
        unsafe { kCAFillModeRemoved }
    }
}

define_obj_type!(
    #[doc(alias = "CAAnimation")]
    pub Animation(ns::Id),
    sym CAAnimation
);

impl Animation {
    #[objc::msg_send(timingFunction)]
    pub fn timing_fn(&self) -> Option<&ca::MediaTimingFn>;

    #[objc::msg_send(setTimingFunction:)]
    pub fn set_timing_fn(&mut self, val: Option<&ca::MediaTimingFn>);

    /// Whether the animation leaves its layer once it is over. Default is true.
    #[objc::msg_send(isRemovedOnCompletion)]
    pub fn is_removed_on_completion(&self) -> bool;

    #[objc::msg_send(setRemovedOnCompletion:)]
    pub fn set_removed_on_completion(&mut self, val: bool);
}

/// CAMediaTiming
impl Animation {
    /// When it begins, in its parent's time. Default is 0.
    #[objc::msg_send(beginTime)]
    pub fn begin_time(&self) -> ns::TimeInterval;

    #[objc::msg_send(setBeginTime:)]
    pub fn set_begin_time(&mut self, val: ns::TimeInterval);

    /// Its length in seconds. Default is 0, which a layer takes as the transaction's
    /// duration (0.25 s).
    #[objc::msg_send(duration)]
    pub fn duration(&self) -> ns::TimeInterval;

    #[objc::msg_send(setDuration:)]
    pub fn set_duration(&mut self, val: ns::TimeInterval);

    #[objc::msg_send(speed)]
    pub fn speed(&self) -> f32;

    #[objc::msg_send(setSpeed:)]
    pub fn set_speed(&mut self, val: f32);

    #[objc::msg_send(timeOffset)]
    pub fn time_offset(&self) -> ns::TimeInterval;

    #[objc::msg_send(setTimeOffset:)]
    pub fn set_time_offset(&mut self, val: ns::TimeInterval);

    #[objc::msg_send(repeatCount)]
    pub fn repeat_count(&self) -> f32;

    #[objc::msg_send(setRepeatCount:)]
    pub fn set_repeat_count(&mut self, val: f32);

    #[objc::msg_send(repeatDuration)]
    pub fn repeat_duration(&self) -> ns::TimeInterval;

    #[objc::msg_send(setRepeatDuration:)]
    pub fn set_repeat_duration(&mut self, val: ns::TimeInterval);

    #[objc::msg_send(autoreverses)]
    pub fn autoreverses(&self) -> bool;

    #[objc::msg_send(setAutoreverses:)]
    pub fn set_autoreverses(&mut self, val: bool);

    /// What the layer shows outside the animation's active time. Default is
    /// [`FillMode::removed`].
    #[objc::msg_send(fillMode)]
    pub fn fill_mode(&self) -> arc::R<FillMode>;

    #[objc::msg_send(setFillMode:)]
    pub fn set_fill_mode(&mut self, val: &FillMode);
}

define_obj_type!(
    /// An animation of one of a layer's properties, named by key path.
    #[doc(alias = "CAPropertyAnimation")]
    pub PropAnimation(Animation),
    sym CAPropertyAnimation
);

impl PropAnimation {
    #[objc::msg_send(keyPath)]
    pub fn key_path(&self) -> Option<arc::R<ns::String>>;

    #[objc::msg_send(setKeyPath:)]
    pub fn set_key_path(&mut self, val: Option<&ns::String>);

    /// Whether its values are added to the property's current one. Default is false.
    #[objc::msg_send(isAdditive)]
    pub fn is_additive(&self) -> bool;

    #[objc::msg_send(setAdditive:)]
    pub fn set_additive(&mut self, val: bool);

    #[objc::msg_send(isCumulative)]
    pub fn is_cumulative(&self) -> bool;

    #[objc::msg_send(setCumulative:)]
    pub fn set_cumulative(&mut self, val: bool);
}

define_obj_type!(
    /// A property going from one value to another: any of `from`, `to` and `by` given, the
    /// rest taken from the layer's current value.
    #[doc(alias = "CABasicAnimation")]
    pub BasicAnimation(PropAnimation),
    sym CABasicAnimation
);

impl BasicAnimation {
    #[objc::msg_send(animationWithKeyPath:)]
    pub fn with_key_path(path: Option<&ns::String>) -> arc::R<Self>;

    #[objc::msg_send(fromValue)]
    pub fn from_value(&self) -> Option<arc::R<ns::Id>>;

    #[objc::msg_send(setFromValue:)]
    pub fn set_from_value(&mut self, val: Option<&ns::Id>);

    #[objc::msg_send(toValue)]
    pub fn to_value(&self) -> Option<arc::R<ns::Id>>;

    #[objc::msg_send(setToValue:)]
    pub fn set_to_value(&mut self, val: Option<&ns::Id>);

    #[objc::msg_send(byValue)]
    pub fn by_value(&self) -> Option<arc::R<ns::Id>>;

    #[objc::msg_send(setByValue:)]
    pub fn set_by_value(&mut self, val: Option<&ns::Id>);
}

define_obj_type!(
    /// A basic animation paced by a spring. Its `duration` is not derived from the spring:
    /// set it to [`Self::settling_duration`] for the spring to come to rest.
    #[doc(alias = "CASpringAnimation")]
    pub SpringAnimation(BasicAnimation),
    sym CASpringAnimation
);

impl arc::A<SpringAnimation> {
    #[objc::msg_send(initWithPerceptualDuration:bounce:)]
    #[objc::available(macos = 14.0, ios = 17.0, tvos = 17.0, visionos = 1.0)]
    pub fn init_with_perceptual_duration_bounce(
        self,
        perceptual_duration: ns::TimeInterval,
        bounce: crate::cg::Float,
    ) -> arc::R<SpringAnimation>;
}

impl SpringAnimation {
    #[objc::msg_send(animationWithKeyPath:)]
    pub fn with_key_path(path: Option<&ns::String>) -> arc::R<Self>;

    /// A spring described as it feels: how long it seems to take, and how much it
    /// overshoots (0 for none, up to 1). The key path is set afterwards.
    #[objc::available(macos = 14.0, ios = 17.0, tvos = 17.0, visionos = 1.0)]
    #[allow(unused_unsafe)]
    pub fn with_perceptual_duration_bounce(
        perceptual_duration: ns::TimeInterval,
        bounce: crate::cg::Float,
    ) -> arc::R<Self> {
        // The class is always there, its initializer not: unsafe below its OS versions.
        unsafe { Self::alloc().init_with_perceptual_duration_bounce(perceptual_duration, bounce) }
    }

    /// Default is 1.
    #[objc::msg_send(mass)]
    pub fn mass(&self) -> crate::cg::Float;

    #[objc::msg_send(setMass:)]
    pub fn set_mass(&mut self, val: crate::cg::Float);

    /// Default is 100.
    #[objc::msg_send(stiffness)]
    pub fn stiffness(&self) -> crate::cg::Float;

    #[objc::msg_send(setStiffness:)]
    pub fn set_stiffness(&mut self, val: crate::cg::Float);

    /// Default is 10.
    #[objc::msg_send(damping)]
    pub fn damping(&self) -> crate::cg::Float;

    #[objc::msg_send(setDamping:)]
    pub fn set_damping(&mut self, val: crate::cg::Float);

    #[objc::msg_send(initialVelocity)]
    pub fn initial_velocity(&self) -> crate::cg::Float;

    #[objc::msg_send(setInitialVelocity:)]
    pub fn set_initial_velocity(&mut self, val: crate::cg::Float);

    /// How long the spring takes to come to rest, from its parameters.
    #[objc::msg_send(settlingDuration)]
    pub fn settling_duration(&self) -> ns::TimeInterval;

    #[objc::msg_send(perceptualDuration)]
    #[objc::available(macos = 14.0, ios = 17.0, tvos = 17.0, visionos = 1.0)]
    pub fn perceptual_duration(&self) -> ns::TimeInterval;

    #[objc::msg_send(bounce)]
    #[objc::available(macos = 14.0, ios = 17.0, tvos = 17.0, visionos = 1.0)]
    pub fn bounce(&self) -> crate::cg::Float;
}

define_obj_type!(
    #[doc(alias = "CATransitionType")]
    pub TransitionType(ns::String)
);

impl TransitionType {
    #[doc(alias = "kCATransitionFade")]
    pub fn fade() -> &'static Self {
        unsafe { kCATransitionFade }
    }

    #[doc(alias = "kCATransitionMoveIn")]
    pub fn move_in() -> &'static Self {
        unsafe { kCATransitionMoveIn }
    }

    #[doc(alias = "kCATransitionPush")]
    pub fn push() -> &'static Self {
        unsafe { kCATransitionPush }
    }

    #[doc(alias = "kCATransitionReveal")]
    pub fn reveal() -> &'static Self {
        unsafe { kCATransitionReveal }
    }
}

define_obj_type!(
    #[doc(alias = "CATransitionSubtype")]
    pub TransitionSubtype(ns::String)
);

impl TransitionSubtype {
    #[doc(alias = "kCATransitionFromRight")]
    pub fn from_right() -> &'static Self {
        unsafe { kCATransitionFromRight }
    }

    #[doc(alias = "kCATransitionFromLeft")]
    pub fn from_left() -> &'static Self {
        unsafe { kCATransitionFromLeft }
    }

    #[doc(alias = "kCATransitionFromTop")]
    pub fn from_top() -> &'static Self {
        unsafe { kCATransitionFromTop }
    }

    #[doc(alias = "kCATransitionFromBottom")]
    pub fn from_bottom() -> &'static Self {
        unsafe { kCATransitionFromBottom }
    }
}

define_obj_type!(
    /// A transition between a layer's states: added to the layer, it animates what the
    /// layer shows next (its contents set, sublayers added or removed, hidden changed).
    #[doc(alias = "CATransition")]
    pub Transition(Animation),
    sym CATransition
);

impl Transition {
    /// Default is [`TransitionType::fade`].
    #[objc::msg_send(type)]
    pub fn type_(&self) -> arc::R<TransitionType>;

    #[objc::msg_send(setType:)]
    pub fn set_type(&mut self, val: &TransitionType);

    #[objc::msg_send(subtype)]
    pub fn subtype(&self) -> Option<arc::R<TransitionSubtype>>;

    #[objc::msg_send(setSubtype:)]
    pub fn set_subtype(&mut self, val: Option<&TransitionSubtype>);

    #[objc::msg_send(startProgress)]
    pub fn start_progress(&self) -> f32;

    #[objc::msg_send(setStartProgress:)]
    pub fn set_start_progress(&mut self, val: f32);

    #[objc::msg_send(endProgress)]
    pub fn end_progress(&self) -> f32;

    #[objc::msg_send(setEndProgress:)]
    pub fn set_end_progress(&mut self, val: f32);
}

define_obj_type!(
    /// Animations run together, in the group's time.
    #[doc(alias = "CAAnimationGroup")]
    pub AnimationGroup(Animation),
    sym CAAnimationGroup
);

impl AnimationGroup {
    #[objc::msg_send(animations)]
    pub fn animations(&self) -> Option<arc::R<ns::Array<Animation>>>;

    #[objc::msg_send(setAnimations:)]
    pub fn set_animations(&mut self, val: Option<&ns::Array<Animation>>);
}

/// Animations
impl ca::Layer {
    /// Adds a copy of `anim` to the layer, replacing the one under `key` if there is one.
    /// Runs from the next commit of the current transaction. A [`Transition`] always goes
    /// under the layer's one transition key, whatever `key` is.
    #[objc::msg_send(addAnimation:forKey:)]
    pub fn add_animation(&mut self, anim: &Animation, key: Option<&ns::String>);

    #[objc::msg_send(animationForKey:)]
    pub fn animation_for_key(&self, key: &ns::String) -> Option<arc::R<Animation>>;

    /// A copy of the layer as it is on screen now, its running animations applied: where an
    /// animation that takes over from them starts. `None` for a layer not committed yet.
    #[objc::msg_send(presentationLayer)]
    pub fn presentation_layer(&self) -> Option<arc::R<Self>>;

    /// The layer a presentation layer is the copy of; itself for a model layer.
    #[objc::msg_send(modelLayer)]
    pub fn model_layer(&self) -> arc::R<Self>;
}

#[link(name = "QuartzCore", kind = "framework")]
unsafe extern "C" {
    static kCAFillModeForwards: &'static FillMode;
    static kCAFillModeBackwards: &'static FillMode;
    static kCAFillModeBoth: &'static FillMode;
    static kCAFillModeRemoved: &'static FillMode;

    static kCATransitionFade: &'static TransitionType;
    static kCATransitionMoveIn: &'static TransitionType;
    static kCATransitionPush: &'static TransitionType;
    static kCATransitionReveal: &'static TransitionType;

    static kCATransitionFromRight: &'static TransitionSubtype;
    static kCATransitionFromLeft: &'static TransitionSubtype;
    static kCATransitionFromTop: &'static TransitionSubtype;
    static kCATransitionFromBottom: &'static TransitionSubtype;
}

#[cfg(test)]
mod tests {
    use crate::{ca, ns, objc::Obj};

    #[test]
    fn basics() {
        let mut layer = ca::Layer::new();

        let mut fade = ca::Transition::new();
        fade.set_duration(0.15);
        assert_eq!(fade.duration(), 0.15);
        assert!(fade.type_().is_equal(ca::TransitionType::fade()));
        fade.set_type(ca::TransitionType::push());
        fade.set_subtype(Some(ca::TransitionSubtype::from_left()));
        // A transition goes under the layer's one transition key, whatever key is given.
        layer.add_animation(&fade, Some(ns::str!(c"fade")));
        assert!(layer.animation_for_key(ns::str!(c"transition")).is_some());

        let mut spring = ca::SpringAnimation::with_perceptual_duration_bounce(0.3, 0.3);
        spring.set_key_path(Some(ns::str!(c"transform.scale")));
        spring.set_from_value(Some(ns::Number::with_f64(1.0).as_id_ref()));
        spring.set_to_value(Some(ns::Number::with_f64(0.9).as_id_ref()));
        assert!(spring.settling_duration() > 0.0);
        assert!((spring.bounce() - 0.3).abs() < 1e-6);
        spring.set_fill_mode(ca::FillMode::both());
        assert!(spring.fill_mode().is_equal(ca::FillMode::both()));
        layer.add_animation(&spring, Some(ns::str!(c"press")));
        assert!(layer.animation_for_key(ns::str!(c"press")).is_some());

        let mut basic = ca::BasicAnimation::with_key_path(Some(ns::str!(c"opacity")));
        basic.set_removed_on_completion(false);
        assert!(!basic.is_removed_on_completion());
        assert_eq!(basic.key_path().unwrap().to_string(), "opacity");

        let mut group = ca::AnimationGroup::new();
        group.set_animations(Some(&ns::Array::from_slice(&[&*basic as &ca::Animation])));
        assert_eq!(group.animations().unwrap().len(), 1);

        assert!(layer.presentation_layer().is_none());
        layer.remove_all_animations();
    }
}
