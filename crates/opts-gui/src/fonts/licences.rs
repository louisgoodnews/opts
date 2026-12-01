//! Licence texts of the bundled fonts: the full texts of `assets/fonts/LICENSE-*.txt`, compiled
//! into the binary. The SIL Open Font License 1.1 and the Apache License 2.0 require the licence
//! to accompany the font software, and the Help -> About screen shows these texts.

/// `(font family, licence text)` for each bundled font file, in the order of the About screen.
/// The Noto Sans licence covers its three weights.
pub const LICENCE_TEXTS: &[(&str, &str)] = &[
    (
        "Noto Sans", // l10n-ok: proper name of the font family, not translated
        include_str!("../../assets/fonts/LICENSE-OFL-NotoSans.txt"),
    ),
    (
        "JetBrains Mono", // l10n-ok: proper name of the font family, not translated
        include_str!("../../assets/fonts/LICENSE-OFL-JetBrainsMono.txt"),
    ),
    (
        "DejaVu Sans", // l10n-ok: proper name of the font family, not translated
        include_str!("../../assets/fonts/LICENSE-DejaVu.txt"),
    ),
    (
        "Material Icons", // l10n-ok: proper name of the font family, not translated
        include_str!("../../assets/fonts/LICENSE-MaterialIcons.txt"),
    ),
];
