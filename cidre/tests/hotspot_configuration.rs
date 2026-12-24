#![cfg(all(target_os = "ios", feature = "ne"))]
use cidre::{
    ne::{HotspotCfg, HotspotCfgError},
    ns, objc,
};

#[test]
fn error_matches_domain_and_code() {
    objc::ar_pool(|| {
        let associated = HotspotCfgError::AlreadyAssociated;
        let error = ns::Error::with_domain(HotspotCfgError::domain(), 13, None);
        assert!(associated.matches(&error));
        assert!(!HotspotCfgError::Pending.matches(&error));
        assert!(!associated.matches(&ns::Error::with_posix(13, None)));
    });
}

#[test]
fn configurations() {
    objc::ar_pool(|| {
        let _manager = cidre::ne::HotspotCfgManager::shared();
        let ssid = ns::str!(c"Cidre-test");
        let mut open = HotspotCfg::with_ssid(ssid);
        open.set_join_once(true);
        assert!(open.join_once());
        open.set_hidden(true);
        assert!(open.hidden());
        assert!(open.ssid().is_equal(ssid));
        let secured = HotspotCfg::with_ssid_passphrase_is_wep(ssid, ns::str!(c"password"), false);
        assert!(secured.ssid().is_equal(ssid));
    });
}
