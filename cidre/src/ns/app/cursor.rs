//! NSCursor.h standard cursor images.
use crate::{arc, define_obj_type, define_opts, ns, objc};

define_obj_type!(
    #[doc(alias = "NSCursor")]
    pub Cursor(ns::Id),
    sym NSCursor
);
impl Cursor {
    #[objc::msg_send(arrowCursor)]
    pub fn arrow() -> arc::R<Self>;
    #[objc::msg_send(openHandCursor)]
    pub fn open_hand() -> arc::R<Self>;
    #[objc::msg_send(closedHandCursor)]
    pub fn closed_hand() -> arc::R<Self>;
    #[objc::msg_send(crosshairCursor)]
    pub fn crosshair() -> arc::R<Self>;

    /// The cursor for resizing a frame (a window, a selection) by the edge or corner at
    /// `position`, in the directions it can still go.
    #[objc::msg_send(frameResizeCursorFromPosition:inDirections:)]
    pub fn frame_resize(
        position: CursorFrameResizePosition,
        directions: CursorFrameResizeDirections,
    ) -> arc::R<Self>;

    #[objc::msg_send(set)]
    pub fn set(&self);
}

define_opts!(
    /// The edge or corner of a frame a resize is made from.
    #[doc(alias = "NSCursorFrameResizePosition")]
    pub CursorFrameResizePosition(usize)
);

impl CursorFrameResizePosition {
    pub const TOP: Self = Self(1 << 0);
    pub const LEFT: Self = Self(1 << 1);
    pub const BOTTOM: Self = Self(1 << 2);
    pub const RIGHT: Self = Self(1 << 3);
    pub const TOP_LEFT: Self = Self(Self::TOP.0 | Self::LEFT.0);
    pub const TOP_RIGHT: Self = Self(Self::TOP.0 | Self::RIGHT.0);
    pub const BOTTOM_LEFT: Self = Self(Self::BOTTOM.0 | Self::LEFT.0);
    pub const BOTTOM_RIGHT: Self = Self(Self::BOTTOM.0 | Self::RIGHT.0);
}

define_opts!(
    /// Where a frame's edge can still be dragged: into the frame, out of it, or both.
    #[doc(alias = "NSCursorFrameResizeDirections")]
    pub CursorFrameResizeDirections(usize)
);

impl CursorFrameResizeDirections {
    pub const INWARD: Self = Self(1 << 0);
    pub const OUTWARD: Self = Self(1 << 1);
    pub const ALL: Self = Self(Self::INWARD.0 | Self::OUTWARD.0);
}
