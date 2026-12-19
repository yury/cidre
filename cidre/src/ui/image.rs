#[cfg(not(target_os = "watchos"))]
use crate::ui;
use crate::{arc, define_obj_type, ns, objc};

define_obj_type!(
    #[doc(alias = "UIImage")]
    pub Image(ns::Id),
    sym UIImage
);

impl ns::ItemProviderWriting for Image {}

impl Image {
    #[objc::msg_send(size)]
    pub fn size(&self) -> crate::cg::Size;

    #[objc::msg_send(drawInRect:)]
    pub fn draw_in_rect(&self, rect: crate::cg::Rect);

    /// An image from the main bundle's asset catalog or resources.
    #[objc::msg_send(imageNamed:)]
    pub fn with_name(name: &ns::String) -> Option<arc::R<Self>>;

    #[objc::msg_send(imageWithCGImage:)]
    pub fn with_cg_image(image: &crate::cg::Image) -> arc::R<Self>;

    #[objc::msg_send(systemImageNamed:)]
    #[objc::available(ios = 13.0)]
    pub fn with_sys_name(name: &ns::String) -> Option<arc::R<Self>>;

    #[objc::msg_send(systemImageNamed:withConfiguration:)]
    #[objc::available(ios = 13.0, tvos = 13.0)]
    pub fn with_sys_name_cfg(name: &ns::String, cfg: Option<&ui::ImageCfg>)
    -> Option<arc::R<Self>>;

    /// A new image with the given configuration applied.
    #[objc::msg_send(imageWithConfiguration:)]
    #[objc::available(ios = 13.0, tvos = 13.0)]
    pub fn with_cfg(&self, cfg: &ui::ImageCfg) -> arc::R<Self>;

    #[objc::msg_send(configuration)]
    #[objc::available(ios = 13.0, tvos = 13.0)]
    pub fn cfg(&self) -> Option<arc::R<ui::ImageCfg>>;

    #[objc::init(initWithContentsOfFile:)]
    fn init_with_contents_of_file(self, path: &ns::String) -> Option<arc::R<Image>>;

    #[objc::init(initWithContentsOfURL:)]
    fn init_with_contents_of_url(self, url: &ns::Url) -> Option<arc::R<Image>>;

    #[objc::init(initWithData:)]
    fn init_with_data(self, data: &ns::Data) -> Option<arc::R<Image>>;

    #[inline]
    pub fn with_contents_of_file(path: &ns::String) -> Option<arc::R<Self>> {
        Self::alloc().init_with_contents_of_file(path)
    }

    #[inline]
    pub fn with_contents_of_url(url: &ns::Url) -> Option<arc::R<Self>> {
        Self::alloc().init_with_contents_of_url(url)
    }

    #[inline]
    pub fn with_data(data: &ns::Data) -> Option<arc::R<Self>> {
        Self::alloc().init_with_data(data)
    }
}

/// Preparing for display
impl Image {
    /// The image decoded, ready to draw without decoding on the main thread. Call it off the
    /// main thread; `None` if it cannot be decoded.
    #[objc::msg_send(imageByPreparingForDisplay)]
    #[objc::available(ios = 15.0, tvos = 15.0, watchos = 8.0, visionos = 1.0)]
    pub fn prepared_for_display(&self) -> Option<arc::R<Self>>;

    /// Decodes the image in the background and calls `handler` there with the result.
    #[cfg(feature = "blocks")]
    #[objc::msg_send(prepareForDisplayWithCompletionHandler:)]
    #[objc::available(ios = 15.0, tvos = 15.0, watchos = 8.0, visionos = 1.0)]
    pub fn prepare_for_display_ch(
        &self,
        handler: &mut crate::blocks::SendBlock<fn(image: Option<&Image>)>,
    );

    /// The image scaled to fit `size` and decoded: what a small view of a large picture
    /// needs. Call it off the main thread.
    #[objc::msg_send(imageByPreparingThumbnailOfSize:)]
    #[objc::available(ios = 15.0, tvos = 15.0, watchos = 8.0, visionos = 1.0)]
    pub fn prepared_thumbnail_of_size(&self, size: crate::cg::Size) -> Option<arc::R<Self>>;

    #[cfg(feature = "blocks")]
    #[objc::msg_send(prepareThumbnailOfSize:completionHandler:)]
    #[objc::available(ios = 15.0, tvos = 15.0, watchos = 8.0, visionos = 1.0)]
    pub fn prepare_thumbnail_of_size_ch(
        &self,
        size: crate::cg::Size,
        handler: &mut crate::blocks::SendBlock<fn(image: Option<&Image>)>,
    );
}
