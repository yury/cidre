use crate::{arc, define_obj_type, ns, objc};

/// What a tab view controller shows for choosing a tab.
#[doc(alias = "NSTabViewControllerTabStyle")]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(isize)]
pub enum TabViewControllerTabStyle {
    /// A segmented control over the view; the default.
    #[doc(alias = "NSTabViewControllerTabStyleSegmentedControlOnTop")]
    SegmentedControlOnTop = 0,
    /// A segmented control under the view.
    #[doc(alias = "NSTabViewControllerTabStyleSegmentedControlOnBottom")]
    SegmentedControlOnBottom = 1,
    /// The tabs are items of the window's toolbar: the controller sets its window's
    /// toolbar to its own and is that toolbar's delegate.
    #[doc(alias = "NSTabViewControllerTabStyleToolbar")]
    Toolbar = 2,
    /// No control of the controller's own.
    #[doc(alias = "NSTabViewControllerTabStyleUnspecified")]
    Unspecified = -1,
}

define_obj_type!(
    /// One tab of a tab view: its label, image and the view controller it shows.
    #[doc(alias = "NSTabViewItem")]
    pub TabViewItem(ns::Id),
    sym NSTabViewItem
);

impl TabViewItem {
    /// An item showing `vc`: its label is the view controller's title.
    #[objc::msg_send(tabViewItemWithViewController:)]
    pub fn with_vc(vc: &ns::ViewController) -> arc::R<Self>;

    #[objc::msg_send(identifier)]
    pub fn id(&self) -> Option<arc::R<ns::Id>>;

    #[objc::msg_send(setIdentifier:)]
    pub fn set_id(&mut self, val: Option<&ns::Id>);

    #[objc::msg_send(label)]
    pub fn label(&self) -> arc::R<ns::String>;

    #[objc::msg_send(setLabel:)]
    pub fn set_label(&mut self, val: &ns::String);

    #[objc::msg_send(image)]
    pub fn image(&self) -> Option<arc::R<ns::Image>>;

    #[objc::msg_send(setImage:)]
    pub fn set_image(&mut self, val: Option<&ns::Image>);

    #[objc::msg_send(toolTip)]
    pub fn tool_tip(&self) -> Option<arc::R<ns::String>>;

    #[objc::msg_send(setToolTip:)]
    pub fn set_tool_tip(&mut self, val: Option<&ns::String>);

    #[objc::msg_send(viewController)]
    pub fn vc(&self) -> Option<arc::R<ns::ViewController>>;

    #[objc::msg_send(setViewController:)]
    pub fn set_vc(&mut self, val: Option<&ns::ViewController>);
}

define_obj_type!(
    /// A container showing one of its child view controllers at a time, each in a tab.
    /// The children's views are loaded as their tabs are first selected. It is the
    /// delegate of its tab view and, with [`TabViewControllerTabStyle::Toolbar`], of its
    /// toolbar: an override of one of those delegates' methods calls super.
    #[doc(alias = "NSTabViewController")]
    pub TabViewController(ns::ViewController),
    sym NSTabViewController
);

impl TabViewController {
    #[objc::msg_send(tabStyle)]
    pub fn tab_style(&self) -> TabViewControllerTabStyle;

    #[objc::msg_send(setTabStyle:)]
    pub fn set_tab_style(&mut self, val: TabViewControllerTabStyle);

    /// How one tab's view takes another's place, through
    /// `transitionFromViewController:toViewController:options:completionHandler:`.
    /// Crossfade, allowing user interaction, by default.
    #[objc::msg_send(transitionOptions)]
    pub fn transition_opts(&self) -> ns::ViewControllerTransitionOpts;

    #[objc::msg_send(setTransitionOptions:)]
    pub fn set_transition_opts(&mut self, val: ns::ViewControllerTransitionOpts);

    /// Whether the controller, with no title of its own, has its selected child's.
    /// `true` by default.
    #[objc::msg_send(canPropagateSelectedChildViewControllerTitle)]
    pub fn can_propagate_selected_child_vc_title(&self) -> bool;

    #[objc::msg_send(setCanPropagateSelectedChildViewControllerTitle:)]
    pub fn set_can_propagate_selected_child_vc_title(&mut self, val: bool);

    #[objc::msg_send(tabViewItems)]
    pub fn tab_view_items(&self) -> arc::R<ns::Array<TabViewItem>>;

    #[objc::msg_send(setTabViewItems:)]
    pub fn set_tab_view_items(&mut self, val: &ns::Array<TabViewItem>);

    #[objc::msg_send(selectedTabViewItemIndex)]
    pub fn selected_tab_view_item_index(&self) -> ns::Integer;

    #[objc::msg_send(setSelectedTabViewItemIndex:)]
    pub fn set_selected_tab_view_item_index(&mut self, val: ns::Integer);

    /// Adds `item` after the others. It must have its view controller, whose view is
    /// loaded once the tab is selected.
    #[objc::msg_send(addTabViewItem:)]
    pub fn add_tab_view_item(&mut self, item: &TabViewItem);

    #[objc::msg_send(insertTabViewItem:atIndex:)]
    pub fn insert_tab_view_item_at(&mut self, item: &TabViewItem, index: ns::Integer);

    /// Removes `item`. If it is the selected one, the next (or the one before, with no
    /// next) is selected.
    #[objc::msg_send(removeTabViewItem:)]
    pub fn remove_tab_view_item(&mut self, item: &TabViewItem);

    /// The item showing `vc`, if it is one of the controller's children.
    #[objc::msg_send(tabViewItemForViewController:)]
    pub fn tab_view_item_for_vc(&self, vc: &ns::ViewController) -> Option<arc::R<TabViewItem>>;
}
