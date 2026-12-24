#[cfg(feature = "blocks")]
use crate::blocks;
use crate::{arc, define_cls, define_obj_type, ns, objc};

define_obj_type!(
    #[doc(alias = "NEHotspotConfiguration")]
    pub HotspotCfg(ns::Id)
);

impl HotspotCfg {
    #[crate::api::available(ios = 11.0, watchos = 7.0)]
    define_cls!(sym NEHotspotConfiguration);

    #[objc::init(initWithSSID:)]
    #[objc::available(ios = 11.0, watchos = 7.0)]
    pub fn init_with_ssid(self, ssid: &ns::String) -> arc::R<HotspotCfg>;

    #[objc::init(initWithSSID:passphrase:isWEP:)]
    #[objc::available(ios = 11.0, watchos = 7.0)]
    pub fn init_with_ssid_passphrase_is_wep(
        self,
        ssid: &ns::String,
        passphrase: &ns::String,
        is_wep: bool,
    ) -> arc::R<HotspotCfg>;

    /// An open Wi-Fi network.
    pub fn with_ssid(ssid: &ns::String) -> arc::R<Self> {
        Self::alloc().init_with_ssid(ssid)
    }

    /// Pass false for WPA/WPA2 Personal, true for static WEP.
    pub fn with_ssid_passphrase_is_wep(
        ssid: &ns::String,
        passphrase: &ns::String,
        is_wep: bool,
    ) -> arc::R<Self> {
        Self::alloc().init_with_ssid_passphrase_is_wep(ssid, passphrase, is_wep)
    }

    #[objc::msg_send(SSID)]
    #[objc::available(ios = 11.0, watchos = 7.0)]
    pub fn ssid(&self) -> arc::R<ns::String>;

    #[objc::msg_send(joinOnce)]
    #[objc::available(ios = 11.0, watchos = 7.0)]
    pub fn join_once(&self) -> bool;

    #[objc::msg_send(setJoinOnce:)]
    #[objc::available(ios = 11.0, watchos = 7.0)]
    pub fn set_join_once(&mut self, value: bool);

    #[objc::msg_send(hidden)]
    #[objc::available(ios = 13.0, watchos = 7.0)]
    pub fn hidden(&self) -> bool;

    #[objc::msg_send(setHidden:)]
    #[objc::available(ios = 13.0, watchos = 7.0)]
    pub fn set_hidden(&mut self, value: bool);
}

#[doc(alias = "NEHotspotConfigurationError")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(isize)]
pub enum HotspotCfgError {
    Invalid = 0,
    InvalidSsid = 1,
    InvalidWpaPassphrase = 2,
    InvalidWepPassphrase = 3,
    InvalidEapSettings = 4,
    InvalidHs20Settings = 5,
    InvalidHs20DomainName = 6,
    UserDenied = 7,
    Internal = 8,
    Pending = 9,
    SystemConfiguration = 10,
    Unknown = 11,
    JoinOnceNotSupported = 12,
    AlreadyAssociated = 13,
    ApplicationIsNotInForeground = 14,
    InvalidSsidPrefix = 15,
    UserUnauthorized = 16,
    SystemDenied = 17,
}

impl HotspotCfgError {
    #[doc(alias = "NEHotspotConfigurationErrorDomain")]
    pub fn domain() -> &'static ns::ErrorDomain {
        unsafe { NEHotspotConfigurationErrorDomain }
    }

    pub fn matches(self, err: &ns::Error) -> bool {
        err.code() == self as isize && err.domain().is_equal(Self::domain())
    }
}

unsafe extern "C" {
    static NEHotspotConfigurationErrorDomain: &'static ns::ErrorDomain;
}

define_obj_type!(
    #[doc(alias = "NEHotspotConfigurationManager")]
    pub HotspotCfgManager(ns::Id)
);

impl HotspotCfgManager {
    #[crate::api::available(ios = 11.0, watchos = 7.0)]
    define_cls!(sym NEHotspotConfigurationManager);

    #[objc::msg_send(sharedManager)]
    #[objc::available(ios = 11.0, watchos = 7.0)]
    pub fn shared() -> arc::R<Self>;

    #[cfg(feature = "blocks")]
    #[objc::msg_send(applyConfiguration:completionHandler:)]
    #[objc::available(ios = 11.0, watchos = 7.0)]
    pub fn apply_cfg_ch_block(&self, cfg: &HotspotCfg, ch: Option<&mut blocks::ErrCh>);

    /// Requires the Hotspot Configuration entitlement. The system may ask
    /// the user to approve the join. A nil error means the request succeeded.
    #[cfg(feature = "blocks")]
    pub fn apply_cfg(&self, cfg: &HotspotCfg, ch: impl FnMut(Option<&ns::Error>) + 'static) {
        let mut block = blocks::ErrCh::new1(ch);
        self.apply_cfg_ch_block(cfg, Some(&mut block));
    }

    #[objc::msg_send(removeConfigurationForSSID:)]
    #[objc::available(ios = 11.0, watchos = 7.0)]
    pub fn remove_cfg_for_ssid(&self, ssid: &ns::String);

    #[cfg(feature = "blocks")]
    #[objc::msg_send(getConfiguredSSIDsWithCompletionHandler:)]
    #[objc::available(ios = 11.0, watchos = 7.0)]
    pub fn configured_ssids_ch_block(&self, ch: &mut blocks::EscBlock<fn(&ns::Array<ns::String>)>);

    #[cfg(feature = "blocks")]
    pub fn configured_ssids(&self, ch: impl FnMut(&ns::Array<ns::String>) + 'static) {
        let mut block = blocks::EscBlock::new1(ch);
        self.configured_ssids_ch_block(&mut block);
    }
}
