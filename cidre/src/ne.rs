//! Wi-Fi configuration through NetworkExtension.
//!
//! With the `blocks` feature and the Hotspot Configuration entitlement:
//!
//! ```no_run
//! use cidre::{ne, ns};
//! let mut cfg = ne::HotspotCfg::with_ssid(ns::str!(c"Example"));
//! cfg.set_join_once(true);
//! ne::HotspotCfgManager::shared().apply_cfg(&cfg, |error| {
//!     if let Some(e) = error && !ne::HotspotCfgError::AlreadyAssociated.matches(e) {
//!         eprintln!("Wi-Fi join failed: {e:?}");
//!     }
//! });
//! ```
mod hotspot_configuration_manager;
pub use hotspot_configuration_manager::{HotspotCfg, HotspotCfgError, HotspotCfgManager};

#[link(name = "NetworkExtension", kind = "framework")]
unsafe extern "C" {}
