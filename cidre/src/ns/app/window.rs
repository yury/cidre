use crate::{arc, cg, define_obj_type, define_opts, ns, objc};

define_opts!(
    #[doc(alias = "NSWindowStyleMask")]
    pub StyleMask(usize)
);

impl StyleMask {
    pub const BORDERLESS: Self = Self(0);
    pub const TITLED: Self = Self(1 << 0);
    pub const CLOSABLE: Self = Self(1 << 1);
    pub const MINIATURIZABLE: Self = Self(1 << 2);
    pub const RESIZABLE: Self = Self(1 << 3);

    /// Specifies a window whose titlebar and toolbar have a unified look - that is,
    /// a continuous background. Under the titlebar and toolbar a horizontal separator
    /// line will appear.
    pub const UNIFIED_TITLE_AND_TOOLBAR: Self = Self(1 << 12);

    /// When present, the window will appear full screen. This mask is automatically toggled
    /// when \c -toggleFullScreen: is called.
    pub const FULL_SCREEN: Self = Self(1 << 14);

    /// If set, the \c contentView will consume the full size of the window; it can be combined
    /// with other window style masks, but is only respected for windows with a titlebar.
    /// Utilizing this mask opts-in to layer-backing. Utilize the \c contentLayoutRect or
    /// auto-layout \c contentLayoutGuide to layout views underneath the titlebar/toolbar area.
    pub const FULL_SIZE_CONTENT_VIEW: Self = Self(1 << 15);

    /// Only applicable for \c NSPanel (or a subclass thereof).
    pub const UTILITY_WINDOW: Self = Self(1 << 4);

    /// Only applicable for \c NSPanel (or a subclass thereof).
    pub const DOC_MODAL_WINDOW: Self = Self(1 << 6);

    /// Specifies that a panel that does not activate the owning application.
    /// Only applicable for \c NSPanel (or a subclass thereof).
    pub const NONACTIVATING_PANEL: Self = Self(1 << 7);

    /// Specifies a heads up display panel. Only applicable for \c NSPanel (or a subclass thereof).
    pub const HUD_WINDOW: Self = Self(1 << 13);

    /// undocumented macos 27 window style
    pub const GLASS: Self = Self(1 << 36);
}

define_opts!(
    #[doc(alias = "NSWindowOcclusionState")]
    pub WindowOcclusionState(usize)
);

impl WindowOcclusionState {
    #[doc(alias = "NSWindowOcclusionStateVisible")]
    pub const VISIBLE: Self = Self(1 << 1);
}

define_opts!(
    #[doc(alias = "NSWindowCollectionBehavior")]
    pub CollectionBehavior(usize)
);

impl CollectionBehavior {
    pub const DEFAULT: Self = Self(0);
    pub const CAN_JOIN_ALL_SPACES: Self = Self(1 << 0);
    pub const MOVE_TO_ACTIVE_SPACE: Self = Self(1 << 1);
    pub const MANAGED: Self = Self(1 << 2);
    pub const TRANSIENT: Self = Self(1 << 3);
    pub const STATIONARY: Self = Self(1 << 4);
    pub const PARTICIPATES_IN_CYCLE: Self = Self(1 << 5);
    pub const IGNORES_CYCLE: Self = Self(1 << 6);
    pub const FULL_SCREEN_PRIMARY: Self = Self(1 << 7);
    pub const FULL_SCREEN_AUXILIARY: Self = Self(1 << 8);
    pub const FULL_SCREEN_NONE: Self = Self(1 << 9);
    pub const FULL_SCREEN_ALLOWS_TILING: Self = Self(1 << 11);
    pub const FULL_SCREEN_DISALLOWS_TILING: Self = Self(1 << 12);
    pub const PRIMARY: Self = Self(1 << 16);
    pub const AUXILIARY: Self = Self(1 << 17);
    pub const CAN_JOIN_ALL_APPLICATIONS: Self = Self(1 << 18);
}

#[doc(alias = "NSWindowButton")]
#[derive(Debug, Eq, PartialEq, Copy, Clone)]
#[repr(usize)]
pub enum WindowButton {
    Close,
    Miniaturize,
    Zoom,
    Toolbar,
    DocumentIcon,
    DocumentVersions,
}

#[doc(alias = "NSWindowTitleVisibility")]
#[derive(Debug, Eq, PartialEq, Copy, Clone)]
#[repr(isize)]
pub enum TitleVisibility {
    Visible,
    Hidden,
}

#[doc(alias = "NSWindowToolbarStyle")]
#[repr(isize)]
pub enum ToolbarStyle {
    Automatic,
    Expanded,
    Preference,
    Unified,
    UnifiedCompact,
}

#[doc(alias = "NSWindowLevel")]
#[derive(Debug, Eq, PartialEq, Copy, Clone)]
#[repr(transparent)]
pub struct WindowLevel(pub isize);

impl WindowLevel {
    #[inline]
    pub const fn with_cg(level: cg::WindowLevel) -> Self {
        Self(level.0 as _)
    }
    pub const NORMAL: Self = Self::with_cg(cg::WindowLevel::NORMAL);
    pub const FLOATING: Self = Self::with_cg(cg::WindowLevel::FLOATING);
    pub const SUBMENU: Self = Self::with_cg(cg::WindowLevel::TORN_OFF_MENU);
    pub const TORN_OFF_MENU: Self = Self::with_cg(cg::WindowLevel::TORN_OFF_MENU);
    pub const MAIN_MENU: Self = Self::with_cg(cg::WindowLevel::MAIN_MENU);
    pub const STATUS: Self = Self::with_cg(cg::WindowLevel::STATUS);
    pub const MODAL_PANEL: Self = Self::with_cg(cg::WindowLevel::MODAL_PANEL);
    pub const POP_UP_MENU: Self = Self::with_cg(cg::WindowLevel::POP_UP_MENU);
    pub const SCREEN_SAVER: Self = Self::with_cg(cg::WindowLevel::SCREEN_SAVER);
}

#[doc(alias = "NSTitlebarSeparatorStyle")]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(isize)]
pub enum TitlebarSeparatorStyle {
    Automatic,
    None,
    Line,
    Shadow,
}

define_obj_type!(
   #[doc(alias = "NSWindow")]
   pub Window(ns::Responder),
   sym NSWindow
);

impl Window {
    #[objc::msg_send(contentMinSize)]
    pub fn content_min_size(&self) -> ns::Size;

    #[objc::msg_send(setContentMinSize:)]
    pub fn set_content_min_size(&mut self, val: ns::Size);

    /// The part of the content area not covered by the title bar and toolbar,
    /// in window coordinates.
    /// The responder that receives key events first.
    #[objc::msg_send(firstResponder)]
    pub fn first_responder(&self) -> Option<arc::R<ns::Responder>>;

    /// The pointer's place now, in the window's coordinates, whatever event is being
    /// handled.
    #[objc::msg_send(mouseLocationOutsideOfEventStream)]
    pub fn mouse_location_outside_of_event_stream(&self) -> ns::Point;

    /// Makes `responder` the first responder; `None` makes the window itself first
    /// responder. Returns whether the change was accepted.
    #[objc::msg_send(makeFirstResponder:)]
    pub fn make_first_responder(&mut self, responder: Option<&ns::Responder>) -> bool;

    /// `rect` in the window's coordinates, in the screen's.
    #[objc::msg_send(convertRectToScreen:)]
    pub fn convert_rect_to_screen(&self, rect: ns::Rect) -> ns::Rect;

    #[objc::msg_send(contentLayoutRect)]
    #[objc::available(macos = 10.10)]
    pub fn content_layout_rect(&self) -> ns::Rect;

    #[objc::init(initWithContentRect:styleMask:backing:defer:)]
    pub fn init_with_content_rect_style_mask_backing_defer(
        self,
        content_rect: ns::Rect,
        style: ns::WindowStyleMask,
        backing: ns::BackingStoreType,
        defer: bool,
    ) -> arc::R<Window>;

    pub fn with_content_rect_style_mask_backing_defer(
        content_rect: ns::Rect,
        style: ns::WindowStyleMask,
        backing: ns::BackingStoreType,
        defer: bool,
    ) -> arc::R<Self> {
        Self::alloc().init_with_content_rect_style_mask_backing_defer(
            content_rect,
            style,
            backing,
            defer,
        )
    }

    #[objc::msg_send(title)]
    pub fn title(&self) -> arc::R<ns::String>;

    #[objc::msg_send(setTitle:)]
    pub fn set_title(&mut self, val: &ns::String);

    #[objc::msg_send(subtitle)]
    pub fn subtitle(&self) -> arc::R<ns::String>;

    #[objc::msg_send(setSubtitle:)]
    pub fn set_subtitle(&mut self, val: &ns::String);

    #[objc::msg_send(titleVisibility)]
    pub fn title_visibility(&self) -> ns::WindowTitleVisibility;

    #[objc::msg_send(setTitleVisibility:)]
    pub fn set_title_visibility(&mut self, val: ns::WindowTitleVisibility);

    /// The title bar's close, miniaturize or zoom button, `None` where the style has none.
    #[objc::msg_send(standardWindowButton:)]
    pub fn standard_window_button(&self, button: WindowButton) -> Option<arc::R<ns::Button>>;

    #[objc::msg_send(titlebarAppearsTransparent)]
    pub fn titlebar_appears_transparent(&self) -> bool;

    #[objc::msg_send(setTitlebarAppearsTransparent:)]
    pub fn set_titlebar_appears_transparent(&mut self, val: bool);

    #[objc::msg_send(toolbarStyle)]
    pub fn toolbar_style(&self) -> ns::WindowToolbarStyle;

    #[objc::msg_send(setToolbarStyle:)]
    pub fn set_toolbar_style(&mut self, val: ns::WindowToolbarStyle);

    #[objc::msg_send(titlebarAccessoryViewControllers)]
    pub fn titlebar_accessory_vcs(&self) -> arc::R<ns::Array<ns::TitlebarAccessoryViewController>>;

    #[objc::msg_send(addTitlebarAccessoryViewController:)]
    pub fn add_titlebar_accessory_vc(&mut self, val: &ns::TitlebarAccessoryViewController);

    #[objc::msg_send(insertTitlebarAccessoryViewController:atIndex:)]
    pub fn insert_titlebar_accessory_vc_at(
        &mut self,
        val: &ns::TitlebarAccessoryViewController,
        index: isize,
    );

    #[objc::msg_send(removeTitlebarAccessoryViewControllerAtIndex:)]
    pub fn remove_titlebar_accessory_vc_at(&mut self, index: isize);

    #[objc::msg_send(occlusionState)]
    pub fn occlusion_state(&self) -> ns::WindowOcclusionState;

    #[objc::msg_send(frame)]
    pub fn frame(&self) -> ns::Rect;

    #[objc::msg_send(setFrame:display:)]
    pub fn set_frame_display(&mut self, val: ns::Rect, display: bool);

    #[objc::msg_send(setFrame:display:animate:)]
    pub fn set_frame_display_animate(&mut self, val: ns::Rect, display: bool, animate: bool);

    /// Restores a window frame stored in the application's defaults.
    #[objc::msg_send(setFrameUsingName:)]
    pub fn set_frame_using_name(&mut self, name: &ns::String) -> bool;

    /// Names the frame AppKit saves automatically. Returns false if the name is unavailable.
    #[objc::msg_send(setFrameAutosaveName:)]
    pub fn set_frame_autosave_name(&mut self, name: &ns::String) -> bool;

    #[objc::msg_send(display)]
    pub fn display(&mut self);

    #[objc::msg_send(displayIfNeeded)]
    pub fn display_if_needed(&mut self);

    #[objc::msg_send(addChildWindow:ordered:)]
    pub fn add_child_window(&mut self, window: &ns::Window, ordered: ns::WindowOrderingMode);

    #[objc::msg_send(removeChildWindow:)]
    pub fn remove_child_window(&mut self, window: &ns::Window);

    #[objc::msg_send(collectionBehavior)]
    pub fn collection_behavior(&self) -> CollectionBehavior;

    #[objc::msg_send(setCollectionBehavior:)]
    pub fn set_collection_behavior(&mut self, val: CollectionBehavior);

    #[objc::msg_send(isOnActiveSpace)]
    pub fn is_on_active_space(&self) -> bool;

    #[objc::msg_send(toggleFullScreen:)]
    pub fn toggle_full_screen(&self, sender: Option<&ns::Id>);

    #[objc::msg_send(sendEvent:)]
    pub fn send_event(&self, event: &ns::Event);

    #[objc::msg_send(windowController)]
    pub fn window_controller(&self) -> Option<arc::R<ns::WindowController>>;

    #[objc::msg_send(setWindowController:)]
    pub fn set_window_controller(&mut self, val: Option<&ns::WindowController>);

    #[objc::msg_send(isExcludedFromWindowsMenu)]
    pub fn is_excluded_from_windows_menu(&self) -> bool;

    #[objc::msg_send(setExcludedFromWindowsMenu:)]
    pub fn set_excluded_from_windows_menu(&mut self, val: bool);

    #[objc::msg_send(delegate)]
    pub fn delegate(&self) -> Option<arc::R<AnyWindowDelegate>>;

    #[objc::msg_send(setDelegate:)]
    pub fn set_delegate<D: WindowDelegate>(&mut self, val: Option<&D>);

    #[objc::msg_send(windowNumber)]
    pub fn window_number(&self) -> ns::Integer;

    #[objc::msg_send(styleMask)]
    pub fn style_mask(&self) -> ns::WindowStyleMask;

    #[objc::msg_send(setStyleMask:)]
    pub unsafe fn set_style_mask_throws(&mut self, val: ns::WindowStyleMask);

    pub fn set_style_mask<'ear>(&mut self, val: ns::WindowStyleMask) -> ns::ExResult<'ear> {
        ns::try_catch(|| unsafe { self.set_style_mask_throws(val) })
    }

    /// Asks the window to work its shadow out again from its shape.
    #[objc::msg_send(invalidateShadow)]
    pub fn invalidate_shadow(&mut self);

    #[objc::msg_send(hasShadow)]
    pub fn has_shadow(&self) -> bool;

    #[objc::msg_send(setHasShadow:)]
    pub fn set_has_shadow(&mut self, val: bool);

    #[objc::msg_send(hidesOnDeactivate)]
    pub fn hides_on_deactivate(&self) -> bool;

    #[objc::msg_send(setHidesOnDeactivate:)]
    pub fn set_hides_on_deactivate(&mut self, val: bool);

    #[objc::msg_send(contentAspectRatio)]
    pub fn content_aspect_ratio(&self) -> ns::Size;

    #[objc::msg_send(setContentAspectRatio:)]
    pub fn set_content_aspect_ratio(&mut self, val: ns::Size);

    #[objc::msg_send(isOpaque)]
    pub fn opaque(&self) -> bool;

    #[objc::msg_send(setOpaque:)]
    pub fn set_opaque(&mut self, val: bool);

    #[objc::msg_send(level)]
    pub fn level(&self) -> ns::WindowLevel;

    #[objc::msg_send(setLevel:)]
    pub fn set_level(&mut self, val: ns::WindowLevel);

    #[objc::msg_send(close)]
    pub fn close(&self);

    /// Ends `sheet`, attached to this window; its completion handler gets
    /// `ns::ModalResponse::STOP`.
    #[objc::msg_send(endSheet:)]
    pub fn end_sheet(&mut self, sheet: &ns::Window);

    #[objc::msg_send(isReleasedWhenClosed)]
    pub fn is_released_when_closed(&self) -> bool;

    #[objc::msg_send(setReleasedWhenClosed:)]
    pub fn set_released_when_closed(&mut self, val: bool);

    #[objc::msg_send(hidesOnDeactivate)]
    pub fn hides_on_decative(&self) -> bool;

    #[objc::msg_send(setHidesOnDeactivate:)]
    pub fn set_hides_on_decative(&mut self, val: bool);

    #[objc::msg_send(isMovable)]
    pub fn is_movable(&self) -> bool;

    #[objc::msg_send(setMovable:)]
    pub fn set_movable(&mut self, val: bool);

    #[objc::msg_send(isMovableByWindowBackground)]
    pub fn is_movable_by_window_background(&self) -> bool;

    #[objc::msg_send(setMovableByWindowBackground:)]
    pub fn set_movable_by_window_background(&mut self, val: bool);

    #[objc::msg_send(center)]
    pub fn center(&mut self);

    #[objc::msg_send(dockTile)]
    pub fn dock_tile(&self) -> arc::R<ns::DockTile>;

    #[objc::msg_send(isVisible)]
    pub fn is_visible(&self) -> bool;

    #[objc::msg_send(isKeyWindow)]
    pub fn is_key_window(&self) -> bool;

    #[objc::msg_send(isMainWindow)]
    pub fn is_main_window(&self) -> bool;

    #[objc::msg_send(parentWindow)]
    pub fn parent_window(&self) -> Option<arc::R<Self>>;

    #[objc::msg_send(sheetParent)]
    pub fn sheet_parent(&self) -> Option<arc::R<Self>>;

    #[objc::msg_send(attachedSheet)]
    pub fn attached_sheet(&self) -> Option<arc::R<Self>>;

    #[objc::msg_send(canBecomeKeyWindow)]
    pub fn can_become_key_window(&self) -> bool;

    #[objc::msg_send(canBecomeMainWindow)]
    pub fn can_become_main_window(&self) -> bool;

    #[objc::msg_send(makeKeyWindow)]
    pub fn make_key_window(&self);

    #[objc::msg_send(makeMainWindow)]
    pub fn make_main_window(&self);

    #[objc::msg_send(becomeKeyWindow)]
    pub fn become_key_window(&self);

    #[objc::msg_send(resignKeyWindow)]
    pub fn resign_key_window(&self);

    #[objc::msg_send(becomeMainWindow)]
    pub fn become_main_window(&self);

    #[objc::msg_send(resignMainWindow)]
    pub fn resign_main_window(&self);

    #[objc::msg_send(backingScaleFactor)]
    pub fn backing_scale_factor(&self) -> cg::Float;

    /// The screen the window is on, the one with most of it; `None` when it is off screen.
    #[objc::msg_send(screen)]
    pub fn screen(&self) -> Option<arc::R<ns::Screen>>;

    #[objc::msg_send(isMiniaturized)]
    pub fn is_miniaturized(&self) -> bool;

    #[objc::msg_send(contentView)]
    pub fn content_view(&self) -> Option<arc::R<ns::View>>;

    #[objc::msg_send(setContentView:)]
    pub fn set_content_view(&mut self, val: Option<&ns::View>);

    #[objc::msg_send(makeKeyAndOrderFront:)]
    pub fn make_key_and_order_front(&mut self, sender: Option<&ns::Id>);

    #[objc::msg_send(orderFront:)]
    pub fn order_front(&mut self, sender: Option<&ns::Id>);

    #[objc::msg_send(orderFrontRegardless)]
    pub fn order_front_regardless(&mut self);

    #[objc::msg_send(orderOut:)]
    pub fn order_out(&mut self, sender: Option<&ns::Id>);

    #[objc::msg_send(ignoresMouseEvents)]
    pub fn ignores_mouse_events(&self) -> bool;

    #[objc::msg_send(setIgnoresMouseEvents:)]
    pub fn set_ignores_mouse_events(&mut self, val: bool);

    #[objc::msg_send(backgroundColor)]
    pub fn background_color(&self) -> arc::R<ns::Color>;

    #[objc::msg_send(setBackgroundColor:)]
    pub fn set_background_color(&mut self, val: Option<&ns::Color>);

    #[objc::msg_send(alphaValue)]
    pub fn alpha_value(&self) -> cg::Float;

    #[objc::msg_send(setAlphaValue:)]
    pub fn set_alpha_value(&mut self, val: cg::Float);

    #[objc::msg_send(canHide)]
    pub fn can_hide(&self) -> bool;

    #[objc::msg_send(setCanHide:)]
    pub fn set_can_hide(&mut self, val: bool);
}

/// ns::ViewController Support
impl Window {
    #[objc::msg_send(contentViewController)]
    pub fn content_vc(&self) -> Option<arc::R<ns::ViewController>>;

    #[objc::msg_send(setContentViewController:)]
    pub fn set_content_vc(&mut self, val: Option<&ns::ViewController>);

    #[objc::msg_send(windowWithContentViewController:)]
    pub fn with_content_vc(vc: &ns::ViewController) -> arc::R<Self>;
}

/// Toolbar Support
impl Window {
    #[objc::msg_send(toolbar)]
    pub fn toolbar(&self) -> Option<arc::R<ns::Toolbar>>;

    #[objc::msg_send(setToolbar:)]
    pub fn set_toolbar(&mut self, val: Option<&ns::Toolbar>);

    #[objc::msg_send(toggleToolbarShown:)]
    pub fn toggle_toolbar_shown(&mut self, sender: Option<&ns::Id>);
}

#[objc::protocol(NSWindowDelegate)]
pub trait WindowDelegate: objc::Obj {
    #[objc::optional]
    #[objc::msg_send(windowShouldClose:)]
    fn window_should_close(&mut self, sender: &ns::Window) -> bool;

    #[objc::optional]
    #[objc::msg_send(windowWillResize:toSize:)]
    fn window_will_resize(&mut self, sender: &ns::Window, to_size: cg::Size) -> cg::Size;
}

define_obj_type!(
    pub AnyWindowDelegate(ns::Id)
);

impl WindowDelegate for AnyWindowDelegate {}

impl ns::AnimatablePropContainer for Window {}

pub mod notifications {
    use crate::ns;

    #[doc(alias = "NSWindowDidChangeOcclusionStateNotification")]
    pub fn did_change_occlusion_state() -> &'static ns::NotificationName {
        unsafe { NSWindowDidChangeOcclusionStateNotification }
    }

    #[doc(alias = "NSWindowDidBecomeKeyNotification")]
    pub fn did_become_key() -> &'static ns::NotificationName {
        unsafe { NSWindowDidBecomeKeyNotification }
    }

    #[doc(alias = "NSWindowDidResignKeyNotification")]
    pub fn did_resign_key() -> &'static ns::NotificationName {
        unsafe { NSWindowDidResignKeyNotification }
    }

    #[doc(alias = "NSWindowWillCloseNotification")]
    pub fn will_close() -> &'static ns::NotificationName {
        unsafe { NSWindowWillCloseNotification }
    }

    #[doc(alias = "NSWindowWillEnterFullScreenNotification")]
    pub fn will_enter_full_screen() -> &'static ns::NotificationName {
        unsafe { NSWindowWillEnterFullScreenNotification }
    }

    #[doc(alias = "NSWindowDidEnterFullScreenNotification")]
    pub fn did_enter_full_screen() -> &'static ns::NotificationName {
        unsafe { NSWindowDidEnterFullScreenNotification }
    }

    #[doc(alias = "NSWindowWillExitFullScreenNotification")]
    pub fn will_exit_full_screen() -> &'static ns::NotificationName {
        unsafe { NSWindowWillExitFullScreenNotification }
    }

    #[doc(alias = "NSWindowDidExitFullScreenNotification")]
    pub fn did_exit_full_screen() -> &'static ns::NotificationName {
        unsafe { NSWindowDidExitFullScreenNotification }
    }

    unsafe extern "C" {
        static NSWindowWillCloseNotification: &'static ns::NotificationName;
        static NSWindowWillEnterFullScreenNotification: &'static ns::NotificationName;
        static NSWindowDidEnterFullScreenNotification: &'static ns::NotificationName;
        static NSWindowWillExitFullScreenNotification: &'static ns::NotificationName;
        static NSWindowDidExitFullScreenNotification: &'static ns::NotificationName;
        static NSWindowDidChangeOcclusionStateNotification: &'static ns::NotificationName;
        static NSWindowDidBecomeKeyNotification: &'static ns::NotificationName;
        static NSWindowDidResignKeyNotification: &'static ns::NotificationName;
    }
}
