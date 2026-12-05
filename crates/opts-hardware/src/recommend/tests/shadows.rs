//! Shadow-quality recommendation tests.

use super::*;

#[test]
fn shadow_quality_follows_the_tier() {
    let high = machine(
        (Nvidia, Discrete, Some(12 * 1024)),
        8192,
        8,
        Ssd,
        (1920, 1080),
    );
    let mid = machine(
        (Nvidia, Discrete, Some(4 * 1024)),
        8192,
        8,
        Ssd,
        (1920, 1080),
    );
    let low = machine((Intel, Integrated, None), 8192, 8, Ssd, (1920, 1080));
    let soft = machine(
        (GpuVendor::Software, GpuClass::Software, None),
        8192,
        8,
        Ssd,
        (1920, 1080),
    );
    assert_eq!(recommended_shadow_quality(&high), "high");
    assert_eq!(recommended_shadow_quality(&mid), "medium");
    assert_eq!(recommended_shadow_quality(&low), "low");
    assert_eq!(recommended_shadow_quality(&soft), "off");
    assert_eq!(
        recommended_shadow_quality(&HardwareProfile::default()),
        "medium"
    );
}
