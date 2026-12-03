//! The ambient occlusion setting (`graphics.ao`, M-0122): whether the main camera darkens creases
//! and contact areas. It needs anti-aliasing `off` or `smaa`, because SSAO needs `Msaa::Off`.

use super::*;

/// The ambient occlusion entry of the lighting page (default `off`).
pub fn descriptors() -> Vec<D> {
    vec![d(
        AO_KEY,
        K::Enum(AO_MODES),
        "off",
        112,
        "set-ao",
        "set-ao-desc",
        &["ambient occlusion", "ssao", "contact", "shadow", "crease"],
    )]
}
