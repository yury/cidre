use crate::{arc, blocks, cg, define_obj_type, ns, objc, ui};

#[doc(alias = "UIViewAnimationCurve")]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(isize)]
pub enum ViewAnimationCurve {
    EaseInOut,
    EaseIn,
    EaseOut,
    Linear,
}

#[doc(alias = "UIViewAnimatingState")]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(isize)]
pub enum ViewAnimatingState {
    /// Not started, or over: its animations can be changed.
    Inactive,
    /// Started or paused.
    Active,
    /// Stopped where it was, waiting for [`ViewPropAnimator::finish_animation_at_position`].
    Stopped,
}

#[doc(alias = "UIViewAnimatingPosition")]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(isize)]
pub enum ViewAnimatingPosition {
    End,
    Start,
    Current,
}

define_obj_type!(
    /// A spring's pace for a [`ViewPropAnimator`].
    #[doc(alias = "UISpringTimingParameters")]
    pub SpringTimingParams(ns::Id),
    sym UISpringTimingParameters
);

impl arc::A<SpringTimingParams> {
    #[objc::msg_send(initWithDampingRatio:)]
    pub fn init_with_damping_ratio(self, ratio: cg::Float) -> arc::R<SpringTimingParams>;

    #[objc::msg_send(initWithDampingRatio:initialVelocity:)]
    pub fn init_with_damping_ratio_initial_velocity(
        self,
        ratio: cg::Float,
        velocity: cg::Vector,
    ) -> arc::R<SpringTimingParams>;

    #[objc::msg_send(initWithMass:stiffness:damping:initialVelocity:)]
    pub fn init_with_mass_stiffness_damping_initial_velocity(
        self,
        mass: cg::Float,
        stiffness: cg::Float,
        damping: cg::Float,
        velocity: cg::Vector,
    ) -> arc::R<SpringTimingParams>;

    #[objc::msg_send(initWithDuration:bounce:)]
    #[objc::available(ios = 17.0, tvos = 17.0, visionos = 1.0)]
    pub fn init_with_duration_bounce(
        self,
        duration: ns::TimeInterval,
        bounce: cg::Float,
    ) -> arc::R<SpringTimingParams>;
}

impl SpringTimingParams {
    /// A spring by its damping ratio: 1 comes to rest without overshooting, less bounces.
    /// The animator's duration is how long it takes.
    pub fn with_damping_ratio(ratio: cg::Float) -> arc::R<Self> {
        Self::alloc().init_with_damping_ratio(ratio)
    }

    /// `velocity` in units of the animated distance per second: a gesture's speed, so the
    /// animation carries on from it.
    pub fn with_damping_ratio_initial_velocity(
        ratio: cg::Float,
        velocity: cg::Vector,
    ) -> arc::R<Self> {
        Self::alloc().init_with_damping_ratio_initial_velocity(ratio, velocity)
    }

    /// A physical spring: the animator's duration is ignored, the spring runs until it rests.
    pub fn with_mass_stiffness_damping_initial_velocity(
        mass: cg::Float,
        stiffness: cg::Float,
        damping: cg::Float,
        velocity: cg::Vector,
    ) -> arc::R<Self> {
        Self::alloc()
            .init_with_mass_stiffness_damping_initial_velocity(mass, stiffness, damping, velocity)
    }

    /// A spring described as it feels: how long it seems to take, and how much it
    /// overshoots (0 for none, up to 1).
    #[objc::available(ios = 17.0, tvos = 17.0, visionos = 1.0)]
    #[allow(unused_unsafe)]
    pub fn with_duration_bounce(duration: ns::TimeInterval, bounce: cg::Float) -> arc::R<Self> {
        // The class is always there, its initializer not: unsafe below its OS versions.
        unsafe { Self::alloc().init_with_duration_bounce(duration, bounce) }
    }

    #[objc::msg_send(initialVelocity)]
    pub fn initial_velocity(&self) -> cg::Vector;
}

define_obj_type!(
    /// A cubic Bézier pace for a [`ViewPropAnimator`].
    #[doc(alias = "UICubicTimingParameters")]
    pub CubicTimingParams(ns::Id),
    sym UICubicTimingParameters
);

impl arc::A<CubicTimingParams> {
    #[objc::msg_send(initWithAnimationCurve:)]
    pub fn init_with_curve(self, curve: ViewAnimationCurve) -> arc::R<CubicTimingParams>;

    #[objc::msg_send(initWithControlPoint1:controlPoint2:)]
    pub fn init_with_ctrl_points(self, p1: cg::Point, p2: cg::Point) -> arc::R<CubicTimingParams>;
}

impl CubicTimingParams {
    pub fn with_curve(curve: ViewAnimationCurve) -> arc::R<Self> {
        Self::alloc().init_with_curve(curve)
    }

    pub fn with_ctrl_points(p1: cg::Point, p2: cg::Point) -> arc::R<Self> {
        Self::alloc().init_with_ctrl_points(p1, p2)
    }
}

define_obj_type!(
    /// Animates views' changes and stays in hand meanwhile: paused, scrubbed, reversed,
    /// stopped, or carried on with another pace.
    #[doc(alias = "UIViewPropertyAnimator")]
    pub ViewPropAnimator(ns::Id),
    sym UIViewPropertyAnimator
);

impl arc::A<ViewPropAnimator> {
    /// `params` is a [`SpringTimingParams`] or a [`CubicTimingParams`].
    #[objc::msg_send(initWithDuration:timingParameters:)]
    pub fn init_with_duration_timing_params(
        self,
        duration: ns::TimeInterval,
        params: &ns::Id,
    ) -> arc::R<ViewPropAnimator>;

    #[objc::msg_send(initWithDuration:curve:animations:)]
    pub fn init_with_duration_curve_animations(
        self,
        duration: ns::TimeInterval,
        curve: ViewAnimationCurve,
        animations: Option<&mut blocks::EscBlock<fn()>>,
    ) -> arc::R<ViewPropAnimator>;

    #[objc::msg_send(initWithDuration:dampingRatio:animations:)]
    pub fn init_with_duration_damping_ratio_animations(
        self,
        duration: ns::TimeInterval,
        ratio: cg::Float,
        animations: Option<&mut blocks::EscBlock<fn()>>,
    ) -> arc::R<ViewPropAnimator>;
}

impl ViewPropAnimator {
    /// `params` is a [`SpringTimingParams`] or a [`CubicTimingParams`]. Add what it animates
    /// with [`Self::add_animations`], then [`Self::start_animation`].
    pub fn with_duration_timing_params(
        duration: ns::TimeInterval,
        params: &ns::Id,
    ) -> arc::R<Self> {
        Self::alloc().init_with_duration_timing_params(duration, params)
    }

    pub fn with_duration_curve(
        duration: ns::TimeInterval,
        curve: ViewAnimationCurve,
        animations: impl FnMut() + 'static,
    ) -> arc::R<Self> {
        let mut animations = blocks::EscBlock::new0(animations);
        Self::alloc().init_with_duration_curve_animations(duration, curve, Some(&mut animations))
    }

    pub fn with_duration_damping_ratio(
        duration: ns::TimeInterval,
        ratio: cg::Float,
        animations: impl FnMut() + 'static,
    ) -> arc::R<Self> {
        let mut animations = blocks::EscBlock::new0(animations);
        Self::alloc().init_with_duration_damping_ratio_animations(
            duration,
            ratio,
            Some(&mut animations),
        )
    }

    /// An animator already running, as `UIView`'s block animations start.
    #[objc::msg_send(runningPropertyAnimatorWithDuration:delay:options:animations:completion:)]
    pub fn running_with_duration_delay_opts_ch(
        duration: ns::TimeInterval,
        delay: ns::TimeInterval,
        opts: ui::ViewAnimationOpts,
        animations: &mut blocks::EscBlock<fn()>,
        completion: Option<&mut blocks::EscBlock<fn(position: ViewAnimatingPosition)>>,
    ) -> arc::R<Self>;

    #[objc::msg_send(addAnimations:)]
    pub fn add_animations_block(&mut self, animations: &mut blocks::EscBlock<fn()>);

    /// More to animate; while it runs, the new changes join with the time left.
    pub fn add_animations(&mut self, animations: impl FnMut() + 'static) {
        let mut animations = blocks::EscBlock::new0(animations);
        self.add_animations_block(&mut animations);
    }

    #[objc::msg_send(addCompletion:)]
    pub fn add_completion_block(
        &mut self,
        completion: &mut blocks::EscBlock<fn(position: ViewAnimatingPosition)>,
    );

    /// Called when the animation ends, with where it ended.
    pub fn add_completion(&mut self, completion: impl FnMut(ViewAnimatingPosition) + 'static) {
        let mut completion = blocks::EscBlock::new1(completion);
        self.add_completion_block(&mut completion);
    }

    /// Carries on from where it is with another pace: `params` a [`SpringTimingParams`] or a
    /// [`CubicTimingParams`] (`None` keeps its own), `duration_factor` times its duration
    /// for what is left.
    #[objc::msg_send(continueAnimationWithTimingParameters:durationFactor:)]
    pub fn continue_animation(&mut self, params: Option<&ns::Id>, duration_factor: cg::Float);

    #[objc::msg_send(duration)]
    pub fn duration(&self) -> ns::TimeInterval;

    #[objc::msg_send(delay)]
    pub fn delay(&self) -> ns::TimeInterval;

    /// Whether its views take touches while it runs. Default is true.
    #[objc::msg_send(isUserInteractionEnabled)]
    pub fn is_user_interaction_enabled(&self) -> bool;

    #[objc::msg_send(setUserInteractionEnabled:)]
    pub fn set_user_interaction_enabled(&mut self, val: bool);

    /// Whether it can be paused and stopped. Default is true.
    #[objc::msg_send(isInterruptible)]
    pub fn is_interruptible(&self) -> bool;

    #[objc::msg_send(setInterruptible:)]
    pub fn set_interruptible(&mut self, val: bool);

    /// Whether scrubbing follows [`Self::fraction_complete`] linearly instead of through its
    /// pace. Default is true.
    #[objc::msg_send(scrubsLinearly)]
    pub fn scrubs_linearly(&self) -> bool;

    #[objc::msg_send(setScrubsLinearly:)]
    pub fn set_scrubs_linearly(&mut self, val: bool);

    /// Whether a paused animator that reaches its end finishes. Default is true.
    #[objc::msg_send(pausesOnCompletion)]
    pub fn pauses_on_completion(&self) -> bool;

    #[objc::msg_send(setPausesOnCompletion:)]
    pub fn set_pauses_on_completion(&mut self, val: bool);
}

/// UIViewAnimating
impl ViewPropAnimator {
    #[objc::msg_send(state)]
    pub fn state(&self) -> ViewAnimatingState;

    #[objc::msg_send(isRunning)]
    pub fn is_running(&self) -> bool;

    #[objc::msg_send(isReversed)]
    pub fn is_reversed(&self) -> bool;

    #[objc::msg_send(setReversed:)]
    pub fn set_reversed(&mut self, val: bool);

    /// How far along it is, from 0 to 1. Set while paused, it scrubs.
    #[objc::msg_send(fractionComplete)]
    pub fn fraction_complete(&self) -> cg::Float;

    #[objc::msg_send(setFractionComplete:)]
    pub fn set_fraction_complete(&mut self, val: cg::Float);

    #[objc::msg_send(startAnimation)]
    pub fn start_animation(&mut self);

    #[objc::msg_send(startAnimationAfterDelay:)]
    pub fn start_animation_after_delay(&mut self, delay: ns::TimeInterval);

    #[objc::msg_send(pauseAnimation)]
    pub fn pause_animation(&mut self);

    /// Stops where it is. With `without_finishing` false the views keep their current
    /// values and the completion is not called until
    /// [`Self::finish_animation_at_position`].
    #[objc::msg_send(stopAnimation:)]
    pub fn stop_animation(&mut self, without_finishing: bool);

    #[objc::msg_send(finishAnimationAtPosition:)]
    pub fn finish_animation_at_position(&mut self, position: ViewAnimatingPosition);
}
