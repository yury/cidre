pub mod accessibility;

mod application;
pub use application::App;
pub use application::AppDelegate;
pub use application::AppDelegateImpl;
pub use application::OpenExternalUrlOptsKey;

mod blur_effect;
pub use blur_effect::BlurEffect;
pub use blur_effect::BlurEffectStyle;

mod background_extension_view;
pub use background_extension_view::BackgroundExtensionView;

mod device;
pub use device::BatteryState as DeviceBatteryState;
pub use device::Device;
pub use device::Idiom;
pub use device::notifications as device_notifications;

mod font;
pub use font::Font;

mod paragraph_style;
pub use paragraph_style::LineBreakMode;

mod trait_change_registration;
#[cfg(feature = "blocks")]
pub use trait_change_registration::TraitChangeHandler;
pub use trait_change_registration::TraitChangeRegistration;
pub use trait_change_registration::traits;

mod stack_view;
pub use stack_view::LayoutConstraintAxis;
pub use stack_view::StackView;
pub use stack_view::StackViewAlignment;
pub use stack_view::StackViewDistribution;

#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
mod switch;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use switch::Switch;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use switch::SwitchStyle;

#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
mod slider;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use slider::Slider;

#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
mod stepper;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use stepper::Stepper;

mod text_view;
pub use text_view::TextView;
pub use text_view::notifications as text_view_notifications;

mod font_descriptor;
pub use font_descriptor::FontDesc;
pub use font_descriptor::FontDescClass;
pub use font_descriptor::FontDescSymbolicTraits;
pub use font_descriptor::FontWeight;
pub use font_descriptor::FontWidth;
pub use font_descriptor::TextStyle;

mod geometry;
pub use geometry::Axis;
pub use geometry::DirectionalEdgeInsets;
pub use geometry::DirectionalRectEdge;
pub use geometry::EdgeInsets;
pub use geometry::Offset;
pub use geometry::RectEdge;

mod gesture_recognizer;
pub use gesture_recognizer::AnyGestureRecognizerDelegate;
pub use gesture_recognizer::GestureRecognizer;
pub use gesture_recognizer::GestureRecognizerDelegate;
pub use gesture_recognizer::GestureRecognizerDelegateImpl;
pub use gesture_recognizer::GestureRecognizerState;

mod hover_gesture_recognizer;
pub use hover_gesture_recognizer::HoverGestureRecognizer;

mod pan_gesture_recognizer;
pub use pan_gesture_recognizer::PanGestureRecognizer;

mod tap_gesture_recognizer;
pub use tap_gesture_recognizer::TapGestureRecognizer;

mod pinch_gesture_recognizer;
pub use pinch_gesture_recognizer::PinchGestureRecognizer;

mod swipe_gesture_recognizer;
pub use swipe_gesture_recognizer::SwipeGestureRecognizer;
pub use swipe_gesture_recognizer::SwipeGestureRecognizerDirection;

mod rotation_gesture_recognizer;
pub use rotation_gesture_recognizer::RotationGestureRecognizer;

mod label;
pub use label::Label;

mod image_view;
pub use image_view::ImageView;

mod control;
pub use control::Control;
pub use control::ControlContentHorizontalAlignment;
pub use control::ControlEvents;
pub use control::ControlState;

mod button;
pub use button::Button;
pub use button::ButtonType;

mod text_field;
pub use text_field::AnyTextFieldDelegate;
pub use text_field::TextField;
pub use text_field::TextFieldDelegate;
pub use text_field::TextFieldDelegateImpl;
pub use text_field::notifications as text_field_notifications;

mod text_input;
pub use text_input::KeyInput;

#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
mod search_text_field;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use search_text_field::AnySearchTextFieldDelegate;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use search_text_field::SearchSuggestionItem;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use search_text_field::SearchTextField;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use search_text_field::SearchTextFieldDelegate;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use search_text_field::SearchTextFieldDelegateImpl;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use search_text_field::SearchToken;

mod alert_controller;

#[cfg(feature = "lp")]
mod document_properties;
#[cfg(feature = "lp")]
pub use document_properties::DocumentProps;

mod document_picker_view_controller;
pub use alert_controller::AlertAction;
pub use alert_controller::AlertActionStyle;
pub use alert_controller::AlertController;
pub use alert_controller::AlertControllerStyle;
pub use document_picker_view_controller::AnyDocumentPickerDelegate;
pub use document_picker_view_controller::DocumentPickerDelegate;
pub use document_picker_view_controller::DocumentPickerDelegateImpl;
pub use document_picker_view_controller::DocumentPickerViewController;

mod navigation_bar;
pub use navigation_bar::NavBar;

#[cfg(not(target_os = "watchos"))]
mod visual_effect_view;
#[cfg(not(target_os = "watchos"))]
pub use visual_effect_view::VisualEffectView;

mod bar_button_item_group;
pub use bar_button_item_group::BarButtonItemGroup;

mod responder;
pub use responder::Responder;
pub use responder::ResponderStandardEditActions;
pub use responder::ResponderStandardEditActionsImpl;

#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
mod pasteboard;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use pasteboard::Pasteboard;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use pasteboard::PasteboardDetectionPattern;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use pasteboard::PasteboardItem;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use pasteboard::PasteboardName;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use pasteboard::PasteboardOption;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use pasteboard::name as pasteboard_name;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use pasteboard::notifications as pasteboard_notifications;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use pasteboard::option as pasteboard_option;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use pasteboard::type_list as pasteboard_type_list;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use pasteboard::types as pasteboard_types;

mod touch;
pub use touch::ForceTouchCapability;
pub use touch::Touch;
pub use touch::TouchPhase;
pub use touch::TouchProps;
pub use touch::TouchType;

mod press;
pub use press::Press;

mod event;
pub use event::Event;
pub use event::EventButtonMask;
pub use event::EventSubType;

mod key;
pub use key::Key;

mod key_constants;
pub use key_constants::KeyboardHidUsage;

mod command;
pub use command::KeyModFlags;

mod data_source_translating;
pub use data_source_translating::AnyDataSourceTranslating;
pub use data_source_translating::DataSourceTranslating;

mod diffable_data_source;
pub use diffable_data_source::CollectionViewDiffableDataSrc;
pub use diffable_data_source::CollectionViewDiffableDataSrcReorderingHandlers;
pub use diffable_data_source::CollectionViewDiffableDataSrcSectionSnapshotHandlers;
pub use diffable_data_source::DiffableDataSrcSectionTransaction;
pub use diffable_data_source::DiffableDataSrcTransaction;
#[cfg(feature = "blocks")]
pub use diffable_data_source::{
    CollectionViewDiffableDataSrcCellProvider,
    CollectionViewDiffableDataSrcSupplementaryViewProvider,
};

mod context_menu_configuration;
#[cfg(feature = "blocks")]
pub use context_menu_configuration::ActionProvider as ContextMenuActionProvider;
#[cfg(feature = "blocks")]
pub use context_menu_configuration::ContentPreviewProvider as ContextMenuContentPreviewProvider;
pub use context_menu_configuration::ContextMenuCfg;

#[cfg(target_os = "ios")]
mod activity;
#[cfg(target_os = "ios")]
pub use activity::Activity;
#[cfg(target_os = "ios")]
mod activity_items_configuration;
#[cfg(target_os = "ios")]
pub use activity_items_configuration::{
    ActivityItemsCfg, title_key as activity_items_metadata_title_key,
};
#[cfg(target_os = "ios")]
mod activity_view_controller;
#[cfg(target_os = "ios")]
pub use activity_view_controller::ActivityViewController;
#[cfg(target_os = "ios")]
pub use drag_interaction::{DragInteraction, DragInteractionDelegate, DragInteractionDelegateImpl};
mod context_menu_interaction;
pub use context_menu_interaction::AnyContextMenuInteractionAnimating;
pub use context_menu_interaction::AnyContextMenuInteractionCommitAnimating;
pub use context_menu_interaction::ContextMenuInteraction;
pub use context_menu_interaction::ContextMenuInteractionAnimating;
pub use context_menu_interaction::ContextMenuInteractionCommitAnimating;
pub use context_menu_interaction::{
    ContextMenuInteractionDelegate, ContextMenuInteractionDelegateImpl,
};

mod drag_item;
pub use drag_item::DragItem;

mod drag_interaction;
pub use drag_interaction::AnyDragAnimating;
pub use drag_interaction::DragAnimating;

mod drag_session;
pub use drag_session::AnyDragSession;
pub use drag_session::DragSession;

mod drag_preview_parameters;
pub use drag_preview_parameters::DragPreviewParameters;

mod drag_preview_target;
pub use drag_preview_target::DragPreviewTarget;

mod focus;
pub use focus::FocusUpdateCtx;

mod edit_menu_interaction;
pub use edit_menu_interaction::AnyEditMenuInteractionDelegate;
pub use edit_menu_interaction::EditMenuArrowDirection;
pub use edit_menu_interaction::EditMenuCfg;
pub use edit_menu_interaction::EditMenuInteraction;
pub use edit_menu_interaction::EditMenuInteractionDelegate;
pub use edit_menu_interaction::EditMenuInteractionDelegateImpl;

mod drop_interaction;
pub use drop_interaction::AnyDropInteractionDelegate;
pub use drop_interaction::DropInteraction;
pub use drop_interaction::DropInteractionDelegate;
pub use drop_interaction::DropInteractionDelegateImpl;
pub use drop_interaction::DropOperation;
pub use drop_interaction::DropProposal;

mod feedback_generator;
pub use feedback_generator::CanvasFeedbackGenerator;
pub use feedback_generator::ImpactFeedbackGenerator;
pub use feedback_generator::ImpactFeedbackStyle;
pub use feedback_generator::NotificationFeedbackGenerator;
pub use feedback_generator::NotificationFeedbackType;
pub use feedback_generator::SelectionFeedbackGenerator;

mod drop_session;
pub use drop_session::AnyDropSession;
pub use drop_session::DropSession;

mod focus_animation_coordinator;
pub use focus_animation_coordinator::FocusAnimationCoordinator;

mod targeted_preview;
pub use targeted_preview::TargetedPreview;

mod view;
pub use view::AnyCoordinateSpace;
pub use view::ContentMode as ViewContentMode;
pub use view::CoordinateSpace;
pub use view::View;
pub use view::ViewAnimationOpts;
pub use view::ViewAutoresizing;
pub use view::ViewKeyframeAnimationOpts;

mod spring_loaded_interaction_context;
pub use spring_loaded_interaction_context::AnySpringLoadedInteractionContext;
pub use spring_loaded_interaction_context::SpringLoadedInteractionContext;

mod collection_reusable_view;
pub use collection_reusable_view::CollectionReusableView;

mod collection_view_cell;
pub use collection_view_cell::CollectionViewCell;
pub use collection_view_cell::CollectionViewCellDragState;

mod collection_view_list_cell;
pub use collection_view_list_cell::CollectionViewListCell;

mod cell_accessory;
pub use cell_accessory::CellAccessory;
pub use cell_accessory::CellAccessoryCheckmark;
pub use cell_accessory::CellAccessoryCustomView;
pub use cell_accessory::CellAccessoryDelete;
pub use cell_accessory::CellAccessoryDetail;
pub use cell_accessory::CellAccessoryDisclosureIndicator;
pub use cell_accessory::CellAccessoryDisplayedState;
pub use cell_accessory::CellAccessoryMultiselect;
pub use cell_accessory::CellAccessoryOutlineDisclosure;
pub use cell_accessory::CellAccessoryOutlineDisclosureStyle;
pub use cell_accessory::CellAccessoryPlacement;

mod collection_view_item_registration;
pub use collection_view_item_registration::CollectionViewCellRegistration;
#[cfg(feature = "blocks")]
pub use collection_view_item_registration::CollectionViewCellRegistrationCfgHandler;
pub use collection_view_item_registration::CollectionViewSupplementaryRegistration;
#[cfg(feature = "blocks")]
pub use collection_view_item_registration::CollectionViewSupplementaryRegistrationCfgHandler;

mod collection_view_layout;
pub use collection_view_layout::CollectionViewLayout;
pub use collection_view_layout::CollectionViewLayoutAttrs;
pub use collection_view_layout::CollectionViewScrollDir;
pub use collection_view_layout::element_kind as collection_view_element_kind;

mod collection_view_flow_layout;
pub use collection_view_flow_layout::{
    CollectionViewDelegateFlowLayout, CollectionViewDelegateFlowLayoutImpl,
    CollectionViewFlowLayout,
};

mod collection_view_transition_layout;
pub use collection_view_transition_layout::CollectionViewTransitionLayout;

mod collection_view;
pub use collection_view::AnyCollectionViewDataSrc;
pub use collection_view::AnyCollectionViewDataSrcPrefetching;
pub use collection_view::AnyCollectionViewDelegate;
pub use collection_view::AnyCollectionViewDragDelegate;
pub use collection_view::AnyCollectionViewDropCoordinator;
pub use collection_view::AnyCollectionViewDropDelegate;
pub use collection_view::AnyCollectionViewDropItem;
pub use collection_view::AnyCollectionViewDropPlaceholderCtx;
pub use collection_view::CollectionView;
pub use collection_view::CollectionViewDataSrc;
pub use collection_view::CollectionViewDataSrcImpl;
pub use collection_view::CollectionViewDataSrcPrefetching;
pub use collection_view::CollectionViewDataSrcPrefetchingImpl;
pub use collection_view::CollectionViewDelegate;
pub use collection_view::CollectionViewDelegateImpl;
pub use collection_view::CollectionViewDragDelegate;
pub use collection_view::CollectionViewDragDelegateImpl;
pub use collection_view::CollectionViewDropCoordinator;
pub use collection_view::CollectionViewDropDelegate;
pub use collection_view::CollectionViewDropDelegateImpl;
pub use collection_view::CollectionViewDropIntent;
pub use collection_view::CollectionViewDropItem;
pub use collection_view::CollectionViewDropPlaceholder;
pub use collection_view::CollectionViewDropPlaceholderCtx;
pub use collection_view::CollectionViewDropProposal;
pub use collection_view::CollectionViewFocusUpdateCtx;
pub use collection_view::CollectionViewPlaceholder;
pub use collection_view::CollectionViewReorderingCadence;
pub use collection_view::CollectionViewScrollPos;
pub use collection_view::CollectionViewSelfSizingInvalidation;

mod visual_effect;
pub use visual_effect::VisualEffect;

mod glass_effect;
pub use glass_effect::GlassContainerEffect;
pub use glass_effect::GlassEffect;
pub use glass_effect::GlassEffectStyle;

mod corner_radius;
pub use corner_radius::CornerRadius;

mod corner_configuration;
pub use corner_configuration::CornerCfg;

mod view_layout_region;
pub use view_layout_region::ViewLayoutRegion;
pub use view_layout_region::ViewLayoutRegionAdaptivityAxis;

mod window;
pub use window::Level as WindowLevel;
pub use window::Window;
pub use window::keyboard_notifications;

mod window_scene_placement;
pub use window_scene_placement::WindowScenePlacement;

mod window_scene_standard_placement;
pub use window_scene_standard_placement::WindowSceneStandardPlacement;

mod window_scene_prominent_placement;
pub use window_scene_prominent_placement::WindowSceneProminentPlacement;

mod view_controller;
pub use view_controller::ModalPresentationStyle;
pub use view_controller::ViewController;

pub mod index_path;

mod view_controller_transition;
pub use view_controller_transition::ViewControllerTransition;
pub use view_controller_transition::ZoomTransitionSrcViewProviderCtx;

mod zoom_transition_options;
pub use zoom_transition_options::ZoomTransitionAlignmentRectCtx;
pub use zoom_transition_options::ZoomTransitionInteractionCtx;
pub use zoom_transition_options::ZoomTransitionOpts;

mod navigation_controller;
pub use navigation_controller::NavController;
pub use navigation_controller::NavControllerDelegate;
pub use navigation_controller::NavControllerDelegateImpl;

mod toolbar;
pub use toolbar::Toolbar;

mod tab;
pub use tab::Tab;
pub use tab::TabPlacement;

mod tab_group;
pub use tab_group::SidebarAppearance as TabGroupSidebarAppearance;
pub use tab_group::TabGroup;

mod tab_bar;
pub use tab_bar::TabBar;

#[cfg(target_os = "ios")]
mod tab_accessory;
#[cfg(target_os = "ios")]
pub use tab_accessory::TabAccessory;
#[cfg(target_os = "ios")]
pub use tab_accessory::TabAccessoryEnv;

mod tab_bar_controller;
pub use tab_bar_controller::AnyTabBarControllerDelegate;
pub use tab_bar_controller::TabBarController;
pub use tab_bar_controller::TabBarControllerDelegate;
pub use tab_bar_controller::TabBarControllerDelegateImpl;
pub use tab_bar_controller::TabBarControllerMode;
pub use tab_bar_controller::TabBarMinimizeBehavior;

mod tab_sidebar_item;
pub use tab_sidebar_item::{TabSidebarItem, TabSidebarItemRequest};

mod tab_bar_controller_sidebar;
pub use tab_bar_controller_sidebar::Animating as TabBarControllerSidebarAnimating;
pub use tab_bar_controller_sidebar::Delegate as TabBarControllerSidebarDelegate;
pub use tab_bar_controller_sidebar::DelegateImpl as TabBarControllerSidebarDelegateImpl;
pub use tab_bar_controller_sidebar::Placement as TabBarControllerSidebarPlacement;
pub use tab_bar_controller_sidebar::TabBarControllerSidebar;

#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
mod color_well;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use color_well::ColorWell;

mod segmented_control;
pub use segmented_control::SegmentedControl;

mod color;
pub use color::Color;
pub use color::ColorProminence;

#[cfg(not(target_os = "watchos"))]
mod graphics_image_renderer;
#[cfg(not(target_os = "watchos"))]
pub use graphics_image_renderer::{GraphicsImageRenderer, GraphicsImageRendererCtx};

mod image;
pub use image::Image;

mod image_configuration;
pub use image_configuration::ImageCfg;

mod image_symbol_configuration;
pub use image_symbol_configuration::ImageSymbolCfg;
pub use image_symbol_configuration::ImageSymbolScale;
pub use image_symbol_configuration::ImageSymbolWeight;

mod interaction;
pub use interaction::AnyInteraction;
pub use interaction::Interaction;

mod hover_style;
pub use hover_style::HoverAutomaticEffect;
pub use hover_style::HoverEffect;
pub use hover_style::HoverHighlightEffect;
pub use hover_style::HoverLiftEffect;
pub use hover_style::HoverStyle;
pub use hover_style::Shape;

mod pointer_interaction;
pub use pointer_interaction::AnyPointerInteractionDelegate;
pub use pointer_interaction::PointerEffect;
pub use pointer_interaction::PointerHighlightEffect;
pub use pointer_interaction::PointerHoverEffect;
pub use pointer_interaction::PointerInteraction;
pub use pointer_interaction::PointerInteractionDelegate;
pub use pointer_interaction::PointerInteractionDelegateImpl;
pub use pointer_interaction::PointerLiftEffect;
pub use pointer_interaction::PointerAccessory;
pub use pointer_interaction::PointerAccessoryPosition;
pub use pointer_interaction::PointerRegion;
pub use pointer_interaction::PointerRegionRequest;
pub use pointer_interaction::PointerShape;
pub use pointer_interaction::PointerStyle;

mod view_property_animator;
pub use interaction::InteractionImpl;
pub use view_property_animator::CubicTimingParams;
pub use view_property_animator::SpringTimingParams;
pub use view_property_animator::ViewAnimatingPosition;
pub use view_property_animator::ViewAnimatingState;
pub use view_property_animator::ViewAnimationCurve;
pub use view_property_animator::ViewPropAnimator;

mod hinge;
pub use hinge::Hinge;
pub use hinge::HingeStatus;

mod hinge_interaction;
pub use hinge_interaction::HingeInteraction;
pub use hinge_interaction::HingeInteractionUpdate;
#[cfg(feature = "blocks")]
pub use hinge_interaction::HingeInteractionUpdateHandler;

mod scene_definitions;
pub use scene_definitions::SceneSessionRole;

mod orientation;
pub use orientation::DeviceOrientation;
pub use orientation::Orientation;
pub use orientation::OrientationMask;

pub mod interface;
pub use interface::BarStyle;
pub use interface::DisplayGamut;
pub use interface::LayoutDirection;
pub use interface::SizeClass;
pub use interface::Style;
pub use interface::TraitEnvLayoutDirection;
pub use interface::VerticalBarEdge;

mod update_link;
pub use update_link::UpdateLink;

mod update_info;
pub use update_info::UpdateInfo;

mod update_action_phase;
pub use update_action_phase::UpdateActionPhase;

mod layout_guide;
pub use layout_guide::LayoutGuide;

mod scene;
pub use scene::AnySceneDelegate;
pub use scene::Scene;
pub use scene::SceneDelegate;
pub use scene::SceneDelegateImpl;
pub use scene::notifications as scene_notifications;

mod scene_session;
pub use scene_session::SceneCfg;
pub use scene_session::SceneSession;

mod scene_session_activation_request;
pub use scene_session_activation_request::SceneSessionActivationRequest;

mod scene_options;
pub use scene_options::SceneActivationRequestOpts;
pub use scene_options::SceneCollectionJoinBehavior;
pub use scene_options::SceneConnectionOpts;
pub use scene_options::SceneDestructionRequestOpts;

mod scene_windowing_behaviors;
pub use scene_windowing_behaviors::SceneWindowingBehaviors;

mod screen;
pub use screen::Screen;

mod screen_mode;
pub use screen_mode::ScreenMode;

mod trait_collection;
pub use trait_collection::{MutableTraits, TraitCollection, TraitOverrides};

mod window_scene;
pub use window_scene::SceneSizeRestrictions;
pub use window_scene::WindowScene;
pub use window_scene::WindowSceneDelegate;
pub use window_scene::WindowSceneDelegateImpl;
pub use window_scene::WindowSceneGeometryPreferences;
pub use window_scene::WindowSceneGeometryPreferencesIos;

#[cfg(target_os = "ios")]
mod window_scene_activation_request_options;
#[cfg(target_os = "ios")]
pub use window_scene_activation_request_options::WindowSceneActivationRequestOpts;

mod window_scene_activation_configuration;
pub use window_scene_activation_configuration::WindowSceneActivationConfiguration;

#[inline]
pub fn app_main(
    principal_class_name: Option<&crate::ns::String>,
    delegate_class_name: Option<&crate::ns::String>,
) -> std::ffi::c_int {
    // may be make them public
    unsafe extern "C" {
        fn _NSGetArgc() -> *mut std::ffi::c_int;
        fn _NSGetArgv() -> *mut *mut *mut std::ffi::c_char;
        fn UIApplicationMain(
            argc: std::ffi::c_int,
            argv: *mut *mut std::ffi::c_char,
            principal_class_name: Option<&crate::ns::String>,
            delegate_class_name: Option<&crate::ns::String>,
        ) -> std::ffi::c_int;
    }

    unsafe {
        let argc = *_NSGetArgc();
        let argv = *_NSGetArgv();
        UIApplicationMain(argc, argv, principal_class_name, delegate_class_name)
    }
}

#[link(name = "UIKit", kind = "framework")]
unsafe extern "C" {}

#[link(name = "ui", kind = "static")]
unsafe extern "C" {}

mod button_configuration;
pub use button_configuration::{
    ButtonCfg, CornerStyle as ButtonCfgCornerStyle, Indicator as ButtonCfgIndicator,
    Size as ButtonCfgSize, TitleAlignment as ButtonCfgTitleAlignment,
};
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
mod scene_accessory;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use scene_accessory::SceneAccessory;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
mod scene_accessory_registration;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use scene_accessory_registration::SceneAccessoryRegistration;
mod arrangement_view_controller;
pub use arrangement_view_controller::{
    Arrangement, ArrangementViewController, ArrangementViewState,
    ViewPlacement as ArrangementViewPlacement,
};
mod split_arrangement;
pub use split_arrangement::{
    SplitArrangement, SplitArrangementDimension, SplitArrangementDimensionRange,
    SplitArrangementViewProps,
};
mod overlay_arrangement;
pub use overlay_arrangement::{OverlayArrangement, OverlayArrangementViewProps};
mod split_view_controller;
pub use split_view_controller::{
    BackgroundStyle as SplitViewControllerBackgroundStyle, Column as SplitViewControllerColumn,
    DisplayMode as SplitViewControllerDisplayMode,
    DisplayModeButtonVisibility as SplitViewControllerDisplayModeButtonVisibility,
    SplitViewController, Style as SplitViewControllerStyle,
};
mod view_controller_transition_coordinator;
#[cfg(feature = "blocks")]
pub use view_controller_transition_coordinator::TransitionCoordinatorBlock;
pub use view_controller_transition_coordinator::{TransitionCoordinator, TransitionCoordinatorCtx};
mod view_controller_transitioning;
pub use view_controller_transitioning::{
    ViewControllerTransitioningDelegate, ViewControllerTransitioningDelegateImpl,
};
mod presentation_controller;
pub use presentation_controller::{
    AdaptivePresentationControllerDelegate, AdaptivePresentationControllerDelegateImpl,
    PresentationController,
};
mod popover_presentation_controller;
pub use popover_presentation_controller::{
    AnyPopoverPresentationControllerSrcItem, PopoverArrowDirection, PopoverPresentationController,
    PopoverPresentationControllerDelegate, PopoverPresentationControllerDelegateImpl,
    PopoverPresentationControllerSrcItem, PopoverPresentationControllerSrcItemImpl,
};
mod sheet_presentation_controller;
pub use sheet_presentation_controller::DetentResolutionCtx as SheetPresentationControllerDetentResolutionCtx;
#[cfg(feature = "blocks")]
pub use sheet_presentation_controller::DetentResolver as SheetPresentationControllerDetentResolver;
pub use sheet_presentation_controller::{
    Delegate as SheetPresentationControllerDelegate,
    DelegateImpl as SheetPresentationControllerDelegateImpl,
    Detent as SheetPresentationControllerDetent, DetentId as SheetPresentationControllerDetentId,
    Placement as SheetPresentationControllerPlacement, SheetPresentationController,
};
mod bar_button_item;
pub use bar_button_item::BarButtonItem;
pub use bar_button_item::Style as BarButtonItemStyle;
pub use bar_button_item::SysItem as BarButtonSysItem;
mod navigation_item;
pub use navigation_item::NavItem;
pub use navigation_item::NavItemLargeTitleDisplayMode;
pub use navigation_item::NavItemSearchBarPlacement;
#[cfg(feature = "blocks")]
pub use navigation_item::NavItemTitleMenuProvider;
pub use navigation_item::{NavItemRenameDelegate, NavItemRenameDelegateImpl};

#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
mod search_controller;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use search_controller::{
    AnySearchBarDelegate, AnySearchResultsUpdating, SearchBar, SearchBarDelegate,
    SearchBarDelegateImpl, SearchController, SearchResultsUpdating, SearchResultsUpdatingImpl,
};

#[cfg(all(
    feature = "blocks",
    not(any(target_os = "tvos", target_os = "watchos"))
))]
mod contextual_action;
#[cfg(all(
    feature = "blocks",
    not(any(target_os = "tvos", target_os = "watchos"))
))]
pub use contextual_action::{
    ContextualAction, ContextualActionHandler, ContextualActionStyle, SwipeActionsCfg,
    SwipeActionsCfgProvider,
};

mod bar_minimization;
pub use bar_minimization::BarMinimization;
pub use bar_minimization::BarMinimizationBehavior;
pub use bar_minimization::BarMinimizationRestorationBehavior;
pub use bar_minimization::BarMinimizationSafeAreaAdjustment;

mod content_configuration;
pub use content_configuration::{
    AnyContentConfiguration, ContentConfiguration, ContentConfigurationImpl,
};
mod configuration_state;
pub use configuration_state::AnyConfigurationState;
mod content_unavailable_configuration;
pub use content_unavailable_configuration::{
    ContentUnavailableAlignment, ContentUnavailableButtonProps, ContentUnavailableCfg,
    ContentUnavailableImageProps,
};
mod content_unavailable_text_properties;
pub use content_unavailable_text_properties::ContentUnavailableTextProps;
mod list_content_configuration;
pub use list_content_configuration::BgCfg;
pub use list_content_configuration::ListContentCfg;
pub use list_content_configuration::ListContentImageProps;
pub use list_content_configuration::ListContentTextAlignment;
pub use list_content_configuration::ListContentTextProps;
mod collection_view_compositional_layout;
pub use collection_view_compositional_layout::CollectionLayoutBoundarySupplementaryItem;
pub use collection_view_compositional_layout::CollectionLayoutContainer;
pub use collection_view_compositional_layout::CollectionLayoutDimension;
pub use collection_view_compositional_layout::CollectionLayoutEnvironment;
pub use collection_view_compositional_layout::CollectionLayoutGroup;
pub use collection_view_compositional_layout::CollectionLayoutItem;
pub use collection_view_compositional_layout::CollectionLayoutSection;
pub use collection_view_compositional_layout::CollectionLayoutSectionOrthogonalScrollingBehavior;
#[cfg(feature = "blocks")]
pub use collection_view_compositional_layout::CollectionLayoutSectionProvider;
pub use collection_view_compositional_layout::CollectionLayoutSize;
pub use collection_view_compositional_layout::CollectionViewCompositionalLayout;
pub use collection_view_compositional_layout::ContentInsetsRef;
pub use collection_view_compositional_layout::RectAlignment;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
mod list_separator_configuration;
#[cfg(all(
    feature = "blocks",
    not(any(target_os = "tvos", target_os = "watchos"))
))]
pub use collection_layout_list::ItemSeparatorHandler;
#[cfg(not(any(target_os = "tvos", target_os = "watchos")))]
pub use list_separator_configuration::{ListSeparatorCfg, ListSeparatorVisibility};
mod collection_layout_list;
pub use collection_layout_list::{
    Appearance as CollectionLayoutListAppearance, CollectionLayoutListCfg,
    HeaderMode as CollectionLayoutListHeaderMode,
};

mod scroll_view;
pub use scroll_view::AnyScrollViewDelegate;
pub use scroll_view::ContentInsetAdjustmentBehavior as ScrollViewContentInsetAdjustmentBehavior;
pub use scroll_view::ScrollEdgeEffect;
pub use scroll_view::ScrollView;
pub use scroll_view::ScrollViewDelegate;
pub use scroll_view::ScrollViewDelegateImpl;
pub use scroll_view::ScrollViewKeyboardDismissMode;

mod menu_element;
pub use menu_element::MenuElement;
pub use menu_element::MenuElementAttrs;
pub use menu_element::MenuElementState;

mod key_command;
pub use key_command::Cmd;
pub use key_command::KeyCmd;

mod action;
pub use action::Action;

mod menu;
pub use menu::Menu;
pub use menu::MenuElementSize;
pub use menu::MenuOpts;

mod deferred_menu_element;
pub use deferred_menu_element::DeferredMenuElement;
#[cfg(feature = "blocks")]
pub use deferred_menu_element::DeferredMenuElementCompletion;
pub use deferred_menu_element::DeferredMenuElementProvider;
#[cfg(feature = "blocks")]
pub use deferred_menu_element::DeferredMenuElementProviderBlock;

pub use split_view_controller::Delegate as SplitViewControllerDelegate;
pub use split_view_controller::DelegateImpl as SplitViewControllerDelegateImpl;
