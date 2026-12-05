//! Analysis of a vehicle file: its facts and cabin layout.

use opts_importer::cabin::has_drivpos;
use opts_model::BusRecord;

use super::*;

/// Vehicle facts needed for playability and display.
pub(in crate::extract) struct VehicleFacts {
    pub(super) name: String,
    pub(super) info: Info,
    pub(super) class: Option<&'static str>,
    pub(super) script_share: bool,
    /// Rail vehicle without a `[sound]` block (R11).
    pub(super) silent_rail: bool,
    pub(super) has_driver_cam: bool,
    pub(super) couple_back: Option<String>,
    pub(super) cabin: Option<String>,
    pub(super) refs: Vec<(&'static str, String)>,
}

pub(in crate::extract) fn analyze_vehicle(bus: &BusRecord, fallback_name: &str) -> VehicleFacts {
    let (manufacturer, model, livery) = bus.identity.as_ref().map_or_else(
        || (String::new(), fallback_name.to_string(), String::new()),
        |f| (f.manufacturer.clone(), f.model.clone(), f.livery.clone()),
    );
    let name = if manufacturer.is_empty() {
        model.clone()
    } else {
        format!("{manufacturer} {model}")
    };
    let class = match bus.vehicle_type_raw.as_deref() {
        Some("2") => Some("rail"),
        Some("3") => Some("aircraft"),
        _ => Some("road"),
    };
    let mut refs: Vec<(&'static str, String)> = Vec::new();
    let single = [
        ("model", &bus.model_cfg),
        ("sound", &bus.sound),
        ("sound", &bus.sound_ai_cfg),
        ("model", &bus.paths_cfg),
        ("model", &bus.passengercabin_cfg),
    ];
    for (role, v) in single {
        if let Some(v) = v {
            refs.push((role, v.clone()));
        }
    }
    refs.extend(bus.scripts.iter().map(|s| ("script", s.clone())));
    refs.extend(bus.constfiles.iter().map(|s| ("constfile", s.clone())));
    refs.extend(bus.varnamelists.iter().map(|s| ("script", s.clone())));
    refs.extend(bus.stringvarnamelists.iter().map(|s| ("script", s.clone())));
    let couple_back = bus.couple_back_raw.clone();
    if let Some(t) = &couple_back {
        refs.push(("trailer_rear", t.clone()));
    }
    if let Some(t) = bus
        .couple_front_raw
        .clone()
        .filter(|t| t.to_lowercase().ends_with(".bus") || t.to_lowercase().ends_with(".ovh"))
    {
        refs.push(("trailer_front", t));
    }
    VehicleFacts {
        name,
        info: Info::Vehicle {
            manufacturer,
            model,
            livery,
            description: bus.description.join("\n"),
            mass_tonnes: bus.mass_tonnes.map(f64::from),
        },
        class,
        script_share: bus.script_share_block,
        silent_rail: class == Some("rail") && bus.sound.is_none(),
        has_driver_cam: bus.has_driver_cam,
        couple_back,
        cabin: bus.passengercabin_cfg.clone(),
        refs,
    }
}

pub(in crate::extract) fn cabin_has_drivpos(
    dir: &str,
    cabin: &Option<String>,
    by_rel: &HashMap<String, &FileRec>,
    read: &(dyn Fn(&str) -> Option<Vec<u8>> + Sync),
) -> bool {
    cabin.as_ref().is_some_and(|c| {
        let wanted = under(dir, c).to_lowercase();
        by_rel
            .get(&wanted)
            .and_then(|f| read(&f.rel_path))
            .is_some_and(|b| has_drivpos(&b))
    })
}
