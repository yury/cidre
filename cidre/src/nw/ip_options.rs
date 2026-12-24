use crate::{api, nw};

#[doc(alias = "nw_ip_version_t")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum IpVersion {
    Any = 0,
    V4 = 4,
    V6 = 6,
}

impl nw::ProtocolOpts {
    /// Select an IP version on the internet protocol options of a stack.
    #[doc(alias = "nw_ip_options_set_version")]
    #[api::available(macos = 10.14, ios = 12.0, watchos = 5.0, tvos = 12.0)]
    pub fn ip_set_version(&mut self, version: IpVersion) {
        unsafe { nw_ip_options_set_version(self, version) }
    }
}

unsafe extern "C-unwind" {
    fn nw_ip_options_set_version(options: &mut nw::ProtocolOpts, version: IpVersion);
}
