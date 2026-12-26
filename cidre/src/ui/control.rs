use crate::{arc, define_obj_type, define_opts, ns, objc, ui};

define_opts!(
    #[doc(alias = "UIControlEvents")]
    pub ControlEvents(usize)
);

impl ControlEvents {
    pub const TOUCH_DOWN: Self = Self(1 << 0);
    pub const TOUCH_DOWN_REPEAT: Self = Self(1 << 1);
    pub const TOUCH_DRAG_INSIDE: Self = Self(1 << 2);
    pub const TOUCH_DRAG_OUTSIDE: Self = Self(1 << 3);
    pub const TOUCH_DRAG_ENTER: Self = Self(1 << 4);
    pub const TOUCH_DRAG_EXIT: Self = Self(1 << 5);
    pub const TOUCH_UP_INSIDE: Self = Self(1 << 6);
    pub const TOUCH_UP_OUTSIDE: Self = Self(1 << 7);
    pub const TOUCH_CANCEL: Self = Self(1 << 8);
    pub const VALUE_CHANGED: Self = Self(1 << 12);
    pub const PRIMARY_ACTION_TRIGGERED: Self = Self(1 << 13);
    pub const MENU_ACTION_TRIGGERED: Self = Self(1 << 14);
    pub const EDITING_DID_BEGIN: Self = Self(1 << 16);
    pub const EDITING_CHANGED: Self = Self(1 << 17);
    pub const EDITING_DID_END: Self = Self(1 << 18);
    pub const EDITING_DID_END_ON_EXIT: Self = Self(1 << 19);
    pub const ALL_TOUCH_EVENTS: Self = Self(0x0000_0FFF);
    pub const ALL_EDITING_EVENTS: Self = Self(0x000F_0000);
    pub const ALL_EVENTS: Self = Self(0xFFFF_FFFF);
}

define_opts!(
    #[doc(alias = "UIControlState")]
    pub ControlState(usize)
);

impl ControlState {
    pub const NORMAL: Self = Self(0);
    pub const HIGHLIGHTED: Self = Self(1 << 0);
    pub const DISABLED: Self = Self(1 << 1);
    pub const SELECTED: Self = Self(1 << 2);
    pub const FOCUSED: Self = Self(1 << 3);
}

#[doc(alias = "UIControlContentHorizontalAlignment")]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(isize)]
pub enum ControlContentHorizontalAlignment {
    Center = 0,
    Left = 1,
    Right = 2,
    Fill = 3,
    Leading = 4,
    Trailing = 5,
}

define_obj_type!(
    #[doc(alias = "UIControl")]
    pub Control(ui::View),
    sym UIControl
);

impl Control {
    #[objc::msg_send(contentHorizontalAlignment)]
    pub fn content_horizontal_alignment(&self) -> ControlContentHorizontalAlignment;

    #[objc::msg_send(setContentHorizontalAlignment:)]
    pub fn set_content_horizontal_alignment(&mut self, val: ControlContentHorizontalAlignment);

    #[objc::msg_send(showsMenuAsPrimaryAction)]
    #[objc::available(ios = 14.0)]
    pub fn shows_menu_as_primary_action(&self) -> bool;

    #[objc::msg_send(setShowsMenuAsPrimaryAction:)]
    #[objc::available(ios = 14.0)]
    pub fn set_shows_menu_as_primary_action(&mut self, value: bool);

    /// Does what a tap would: the primary action, or the menu where it is the primary action.
    #[objc::msg_send(performPrimaryAction)]
    #[objc::available(ios = 17.4)]
    pub fn perform_primary_action(&mut self);

    /// The interaction behind the control's menu, while it has one.
    #[objc::msg_send(contextMenuInteraction)]
    #[objc::available(ios = 14.0)]
    pub fn context_menu_interaction(&self) -> Option<arc::R<ui::ContextMenuInteraction>>;

    /// Menu lifecycle callbacks. Subclasses must call the superclass implementation.
    #[objc::msg_send(contextMenuInteraction:willDisplayMenuForConfiguration:animator:)]
    #[objc::available(ios = 14.0, tvos = 17.0)]
    pub fn context_menu_interaction_will_display_menu(
        &mut self,
        interaction: &ui::ContextMenuInteraction,
        configuration: &ui::ContextMenuCfg,
        animator: Option<&ui::AnyContextMenuInteractionAnimating>,
    );

    #[objc::msg_send(contextMenuInteraction:willEndForConfiguration:animator:)]
    #[objc::available(ios = 14.0, tvos = 17.0)]
    pub fn context_menu_interaction_will_end(
        &mut self,
        interaction: &ui::ContextMenuInteraction,
        configuration: &ui::ContextMenuCfg,
        animator: Option<&ui::AnyContextMenuInteractionAnimating>,
    );

    #[objc::msg_send(isEnabled)]
    pub fn is_enabled(&self) -> bool;

    #[objc::msg_send(setEnabled:)]
    pub fn set_enabled(&mut self, val: bool);

    #[objc::msg_send(isSelected)]
    pub fn is_selected(&self) -> bool;

    #[objc::msg_send(setSelected:)]
    pub fn set_selected(&mut self, val: bool);

    #[objc::msg_send(isHighlighted)]
    pub fn is_highlighted(&self) -> bool;

    #[objc::msg_send(setHighlighted:)]
    pub fn set_highlighted(&mut self, val: bool);

    #[objc::msg_send(state)]
    pub fn state(&self) -> ControlState;

    /// Whether a touch is following the control now.
    #[objc::msg_send(isTracking)]
    pub fn is_tracking(&self) -> bool;

    /// Target/action: `action` is sent to `target` (or up the responder chain when `None`).
    #[objc::msg_send(addTarget:action:forControlEvents:)]
    pub fn add_target_action_for_events(
        &mut self,
        target: Option<&ns::Id>,
        action: &objc::Sel,
        events: ControlEvents,
    );

    /// Performs `action` on `events`; its handler gets the action, whose `sender` is this
    /// control.
    #[objc::msg_send(addAction:forControlEvents:)]
    #[objc::available(ios = 14.0)]
    pub fn add_action_for_events(&mut self, action: &ui::Action, events: ControlEvents);

    #[objc::msg_send(removeAction:forControlEvents:)]
    #[objc::available(ios = 14.0)]
    pub fn remove_action_for_events(&mut self, action: &ui::Action, events: ControlEvents);

    #[objc::msg_send(removeTarget:action:forControlEvents:)]
    pub fn remove_target_action_for_events(
        &mut self,
        target: Option<&ns::Id>,
        action: Option<&objc::Sel>,
        events: ControlEvents,
    );
}
