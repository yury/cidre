use crate::{arc, cg, define_obj_type, ns, objc};

/// How far a scroll view lets its content be pulled past its edge.
#[doc(alias = "NSScrollElasticity")]
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(isize)]
#[non_exhaustive]
pub enum ScrollElasticity {
    /// Elastic along the axis when the content is scrollable along it.
    Automatic = 0,
    None = 1,
    Allowed = 2,
}

#[doc(alias = "NSBorderType")]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(usize)]
pub enum BorderType {
    None = 0,
    Line = 1,
    Bezel = 2,
    Groove = 3,
}

define_obj_type!(
    #[doc(alias = "NSScrollView")]
    pub ScrollView(ns::View),
    sym NSScrollView
);

impl ScrollView {
    #[objc::msg_send(setDocumentView:)]
    pub fn set_document_view(&mut self, view: Option<&ns::View>);

    /// The clip view, whose bounds are the scroll position.
    #[objc::msg_send(contentView)]
    pub fn content_view(&self) -> arc::R<ns::View>;

    /// The part of the document on show, in the document's coordinates.
    #[objc::msg_send(documentVisibleRect)]
    pub fn document_visible_rect(&self) -> ns::Rect;

    #[objc::msg_send(setHasHorizontalScroller:)]
    pub fn set_has_horizontal_scroller(&mut self, val: bool);

    #[objc::msg_send(documentView)]
    pub fn document_view(&self) -> Option<arc::R<ns::View>>;

    #[objc::msg_send(borderType)]
    pub fn border_type(&self) -> ns::BorderType;

    #[objc::msg_send(setBorderType:)]
    pub fn set_border_type(&mut self, val: ns::BorderType);

    #[objc::msg_send(setHasVerticalScroller:)]
    pub fn set_has_vertical_scroller(&mut self, val: bool);

    #[objc::msg_send(setAutohidesScrollers:)]
    pub fn set_autohides_scrollers(&mut self, val: bool);

    #[objc::msg_send(setDrawsBackground:)]
    pub fn set_draws_bg(&mut self, val: bool);

    #[objc::msg_send(backgroundColor)]
    pub fn bg_color(&self) -> arc::R<ns::Color>;

    #[objc::msg_send(setBackgroundColor:)]
    pub fn set_bg_color(&mut self, val: &ns::Color);

    #[objc::msg_send(contentInsets)]
    pub fn content_insets(&self) -> ns::EdgeInsets;

    #[objc::msg_send(setContentInsets:)]
    pub fn set_content_insets(&mut self, val: ns::EdgeInsets);

    #[objc::msg_send(scrollerInsets)]
    pub fn scroller_insets(&self) -> ns::EdgeInsets;

    #[objc::msg_send(setScrollerInsets:)]
    pub fn set_scroller_insets(&mut self, val: ns::EdgeInsets);

    /// Whether the insets follow the window's title bar and toolbar. `true` by default.
    #[objc::msg_send(automaticallyAdjustsContentInsets)]
    pub fn automatically_adjusts_content_insets(&self) -> bool;

    #[objc::msg_send(setAutomaticallyAdjustsContentInsets:)]
    pub fn set_automatically_adjusts_content_insets(&mut self, val: bool);

    #[objc::msg_send(contentSize)]
    pub fn content_size(&self) -> cg::Size;

    #[objc::msg_send(horizontalScrollElasticity)]
    pub fn horizontal_scroll_elasticity(&self) -> ns::ScrollElasticity;

    #[objc::msg_send(setHorizontalScrollElasticity:)]
    pub fn set_horizontal_scroll_elasticity(&mut self, val: ns::ScrollElasticity);

    #[objc::msg_send(verticalScrollElasticity)]
    pub fn vertical_scroll_elasticity(&self) -> ns::ScrollElasticity;

    #[objc::msg_send(allowsMagnification)]
    pub fn allows_magnification(&self) -> bool;

    #[objc::msg_send(setAllowsMagnification:)]
    pub fn set_allows_magnification(&mut self, val: bool);

    #[objc::msg_send(magnification)]
    pub fn magnification(&self) -> cg::Float;

    #[objc::msg_send(setMagnification:)]
    pub fn set_magnification(&mut self, val: cg::Float);

    #[objc::msg_send(setMagnification:centeredAtPoint:)]
    pub fn set_magnification_centered_at(&mut self, val: cg::Float, point: cg::Point);

    #[objc::msg_send(magnifyToFitRect:)]
    pub fn magnify_to_fit_rect(&mut self, rect: ns::Rect);

    #[objc::msg_send(minMagnification)]
    pub fn min_magnification(&self) -> cg::Float;

    #[objc::msg_send(setMinMagnification:)]
    pub fn set_min_magnification(&mut self, val: cg::Float);

    #[objc::msg_send(maxMagnification)]
    pub fn max_magnification(&self) -> cg::Float;

    #[objc::msg_send(setMaxMagnification:)]
    pub fn set_max_magnification(&mut self, val: cg::Float);

    #[objc::msg_send(setVerticalScrollElasticity:)]
    pub fn set_vertical_scroll_elasticity(&mut self, val: ns::ScrollElasticity);

    /// Whether a gesture scrolls along the axis it mostly moves along only.
    #[objc::msg_send(usesPredominantAxisScrolling)]
    pub fn uses_predominant_axis_scrolling(&self) -> bool;

    #[objc::msg_send(setUsesPredominantAxisScrolling:)]
    pub fn set_uses_predominant_axis_scrolling(&mut self, val: bool);

    /// Brings the scrollers, and what else follows the scroll position, in line with
    /// the clip view, after its bounds were set directly.
    #[objc::msg_send(reflectScrolledClipView:)]
    pub fn reflect_scrolled_clip_view(&mut self, clip_view: &ns::View);
}

pub mod notifications {
    use crate::ns::NotificationName;

    /// Posted as a user-driven scroll starts: a gesture, or a drag of a scroller.
    #[doc(alias = "NSScrollViewWillStartLiveScrollNotification")]
    pub fn will_start_live_scroll() -> &'static NotificationName {
        unsafe { NSScrollViewWillStartLiveScrollNotification }
    }

    /// Posted as the scroll position changes during a user-driven scroll.
    #[doc(alias = "NSScrollViewDidLiveScrollNotification")]
    pub fn did_live_scroll() -> &'static NotificationName {
        unsafe { NSScrollViewDidLiveScrollNotification }
    }

    /// Posted as a user-driven scroll ends, its momentum over.
    #[doc(alias = "NSScrollViewDidEndLiveScrollNotification")]
    pub fn did_end_live_scroll() -> &'static NotificationName {
        unsafe { NSScrollViewDidEndLiveScrollNotification }
    }

    unsafe extern "C" {
        static NSScrollViewWillStartLiveScrollNotification: &'static NotificationName;
        static NSScrollViewDidLiveScrollNotification: &'static NotificationName;
        static NSScrollViewDidEndLiveScrollNotification: &'static NotificationName;
    }
}
