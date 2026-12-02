use crate::{arc, define_obj_type, ns, objc, ui};

#[objc::protocol(UIResponderStandardEditActions)]
pub trait ResponderStandardEditActions: objc::Obj {
    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(cut:)]
    fn cut(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(copy:)]
    fn copy(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(paste:)]
    fn paste(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(pasteAndMatchStyle:)]
    fn paste_and_match_style(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(pasteAndGo:)]
    fn paste_and_go(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(newFromPasteboard:)]
    fn new_from_pasteboard(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(select:)]
    fn select(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(selectAll:)]
    fn select_all(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(delete:)]
    fn delete(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(makeTextWritingDirectionLeftToRight:)]
    fn make_text_writing_ltr(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(makeTextWritingDirectionRightToLeft:)]
    fn make_text_writing_rtl(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(toggleBoldface:)]
    fn toggle_bold(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(toggleItalics:)]
    fn toggle_italics(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(toggleUnderline:)]
    fn toggle_underline(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(increaseSize:)]
    fn increase_size(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(decreaseSize:)]
    fn decrease_size(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(alignLeft:)]
    fn align_left(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(alignCenter:)]
    fn align_center(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(alignJustified:)]
    fn align_justified(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(alignRight:)]
    fn align_right(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(find:)]
    fn find(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(findAndReplace:)]
    fn find_and_replace(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(findNext:)]
    fn find_next(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(findPrevious:)]
    fn find_previous(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(useSelectionForFind:)]
    fn use_selection_for_find(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(print:)]
    fn print(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(rename:)]
    fn rename(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(duplicate:)]
    fn duplicate(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(move_:)]
    fn move_(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(export:)]
    fn export(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(toggleSidebar:)]
    fn toggle_sidebar(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(toggleInspector:)]
    fn toggle_inspector(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(performClose:)]
    fn perform_close(&mut self, sender: Option<&ns::Id>);

    #[cfg(not(target_os = "watchos"))]
    #[objc::optional]
    #[objc::msg_send(showWritingTools:)]
    fn show_writing_tools(&mut self, sender: Option<&ns::Id>);
}

define_obj_type!(
    #[doc(alias = "UIResponder")]
    pub Responder(ns::Id),
    sym UIResponder
);

impl ResponderStandardEditActions for Responder {}

impl Responder {
    #[objc::msg_send(nextResponder)]
    pub fn next_responder(&self) -> Option<arc::R<Self>>;

    #[objc::msg_send(undoManager)]
    pub fn undo_manager(&self) -> Option<arc::R<ns::UndoManager>>;

    #[objc::msg_send(canPerformAction:withSender:)]
    pub fn can_perform_action(&self, action: &objc::Sel, sender: Option<&ns::Id>) -> bool;

    #[objc::msg_send(canBecomeFirstResponder)]
    pub fn can_become_first_responder(&self) -> bool;

    #[objc::msg_send(becomeFirstResponder)]
    pub fn become_first_responder(&mut self) -> bool;

    #[objc::msg_send(canResignFirstResponder)]
    pub fn can_resign_first_responder(&self) -> bool;

    #[objc::msg_send(resignFirstResponder)]
    pub fn resign_first_responder(&mut self) -> bool;

    #[objc::msg_send(isFirstResponder)]
    pub fn is_first_responder(&self) -> bool;

    #[objc::msg_send(touchesBegan:withEvent:)]
    pub fn touches_began(&mut self, touches: &ns::Set<ui::Touch>, event: Option<&ui::Event>);

    #[objc::msg_send(touchesMoved:withEvent:)]
    pub fn touches_moved(&mut self, touches: &ns::Set<ui::Touch>, event: Option<&ui::Event>);

    #[objc::msg_send(touchesEnded:withEvent:)]
    pub fn touches_ended(&mut self, touches: &ns::Set<ui::Touch>, event: Option<&ui::Event>);

    #[objc::msg_send(touchesCancelled:withEvent:)]
    pub fn touches_cancelled(&mut self, touches: &ns::Set<ui::Touch>, event: Option<&ui::Event>);

    #[objc::msg_send(touchesEstimatedPropertiesUpdated:)]
    pub fn touches_estimated_props_updated(&mut self, touches: &ns::Set<ui::Touch>);
}
