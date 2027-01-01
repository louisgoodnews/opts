//! Unit tests of `opts-hardware/src/allowlist.rs`.

use super::*;

#[test]
fn allowlist_accepts_listed_and_refuses_the_rest() {
    assert!(may_read("/proc/cpuinfo"));
    assert!(may_read("/sys/class/drm/card0/device/vendor"));
    assert!(may_read("/sys/class/drm/card1-HDMI-A-1/modes"));
    assert!(may_read("/sys/devices/system/cpu/cpu0/cache/index3/size"));
    for bad in [
        "/etc/passwd",
        "/etc/hostname",
        "/proc/self/environ",
        "/sys/class/net/eth0/address",
        "/sys/class/dmi/id/product_serial",
        "/sys/class/dmi/id/product_uuid",
        "/sys/class/drm/card0/device/../../../../etc/passwd",
        "/sys/class/drm/card0/x/device/vendor",
        "/proc/cpuinfo/x",
    ] {
        assert!(!may_read(bad), "{bad} must be refused");
    }
    assert_eq!(read("/etc/hostname"), Err(Reason::Unavailable));
    assert_eq!(list("/home"), Err(Reason::Unavailable));
    assert!(!exists("/etc/passwd"));
}

#[test]
fn no_allowlisted_path_names_an_identifier() {
    for (p, _) in READ {
        for word in ["serial", "uuid", "address", "hostname", "environ", "mac"] {
            assert!(!p.contains(word), "{p}");
        }
    }
}
