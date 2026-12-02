use crate::{arc, define_obj_type, ns, objc};

define_obj_type!(
    #[doc(alias = "NSUndoManager")]
    pub UndoManager(ns::Id),
    sym NSUndoManager
);

impl UndoManager {
    #[objc::msg_send(canUndo)]
    pub fn can_undo(&self) -> bool;

    #[objc::msg_send(canRedo)]
    pub fn can_redo(&self) -> bool;

    #[objc::msg_send(undo)]
    pub fn undo(&mut self);

    #[objc::msg_send(redo)]
    pub fn redo(&mut self);

    #[objc::msg_send(removeAllActions)]
    pub fn remove_all_actions(&mut self);

    #[objc::msg_send(undoActionName)]
    pub fn undo_action_name(&self) -> arc::R<ns::String>;

    #[objc::msg_send(redoActionName)]
    pub fn redo_action_name(&self) -> arc::R<ns::String>;

    #[objc::msg_send(setActionName:)]
    pub fn set_action_name(&mut self, val: &ns::String);
}
