//! The OMSI-to-PBR material mapping setting (`graphics.material_model`, M-0122): `legacy` (the
//! default, the look of every earlier build) or `audited` (the mapping of
//! `docs/src/architecture/graphics-overhaul.md`). It applies at the next map load.

use super::*;
use opts_bevy::MaterialModel;

use crate::settings_registry::descriptor::Apply;

/// The material model setting.
pub const MATERIAL_MODEL_KEY: &str = "graphics.material_model";

const MODELS: &[crate::settings_registry::EnumOption] = &[
    opt("legacy", "set-opt-matmodel-legacy"),
    opt("audited", "set-opt-matmodel-audited"),
];

/// The material model the settings hold (`legacy` when missing or unknown).
#[must_use]
pub fn material_model_of(settings: &GameSettings) -> MaterialModel {
    settings
        .raw(MATERIAL_MODEL_KEY)
        .and_then(|word| MaterialModel::parse(&word))
        .unwrap_or_default()
}

/// The material model entry of the lighting page (default `legacy`).
pub fn descriptors() -> Vec<D> {
    let mut entry = d(
        MATERIAL_MODEL_KEY,
        K::Enum(MODELS),
        "legacy",
        115,
        "set-material-model",
        "set-material-model-desc",
        &[
            "material",
            "pbr",
            "roughness",
            "gloss",
            "specular",
            "reflectance",
            "paint",
        ],
    );
    entry.apply = Apply::NextLoad;
    vec![entry]
}
