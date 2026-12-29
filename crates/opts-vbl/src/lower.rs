//! Lowering from VBL [`VehicleDoc`] to `opts-script-lang` source and native acoustics
//! (`D-P23-2`, `D-P23-4`).

use opts_audio_curves::{PortalCurve, RoomAcoustics, PORTAL_MAX_CUTOFF_HZ, PORTAL_MAX_GAIN_DB};

use crate::ast::VehicleDoc;

/// Lower VBL `acoustics` declarations into native [`RoomAcoustics`] and [`PortalCurve`] values.
#[must_use]
pub fn lower_acoustics(doc: &VehicleDoc) -> (Vec<RoomAcoustics>, Vec<PortalCurve>) {
    let rooms = doc
        .rooms
        .iter()
        .map(|r| {
            if r.name == "exterior" && r.lowpass_hz.is_none() && r.gain_db.is_none() {
                RoomAcoustics::exterior()
            } else {
                RoomAcoustics::new(
                    &r.name,
                    r.lowpass_hz.unwrap_or(PORTAL_MAX_CUTOFF_HZ),
                    r.gain_db.unwrap_or(PORTAL_MAX_GAIN_DB),
                )
            }
        })
        .collect();
    let portals = doc
        .portals
        .iter()
        .map(|p| PortalCurve::standard(&p.channel))
        .collect();
    (rooms, portals)
}

/// Convert a parameter value with its declared unit into SI base units (kg, W, Pa, m/s).
fn to_si(value: f64, unit: Option<&str>) -> f64 {
    match unit {
        Some("t") | Some("tonne") => value * 1000.0,
        Some("kW") => value * 1000.0,
        Some("MW") => value * 1_000_000.0,
        Some("kPa") => value * 1000.0,
        Some("bar") => value * 100_000.0,
        Some("kmh") | Some("km/h") => value / 3.6,
        _ => value,
    }
}

/// Lower a parsed [`VehicleDoc`] to deterministic, semicolon-free `opts-script-lang` source.
#[must_use]
pub fn lower_to_opts_script(doc: &VehicleDoc) -> String {
    let mut mass = 18_000.0_f64;
    let mut power = 240_000.0_f64;
    let mut regen = 120_000.0_f64;

    for param in &doc.params {
        let si = to_si(param.value, param.unit.as_deref());
        match param.name.as_str() {
            "mass" => mass = si.max(1.0),
            "power" => power = si.max(0.0),
            "regen" => regen = si.max(0.0),
            _ => {}
        }
    }

    let script_id = doc.name.to_ascii_lowercase();
    format!(
        "script vehicle \"{script_id}\" {{\n\
         \x20\x20let speed = 0.0\n\
         \x20\x20let accel = 0.0\n\
         \x20\x20let mass = {mass:.2}\n\
         \x20\x20let power = {power:.2}\n\
         \x20\x20let regen = {regen:.2}\n\
         \x20\x20on spawn {{\n\
         \x20\x20\x20\x20speed = 0.0\n\
         \x20\x20}}\n\
         \x20\x20on tick(ctx) {{\n\
         \x20\x20\x20\x20let denom = speed\n\
         \x20\x20\x20\x20if denom < 1.5 {{\n\
         \x20\x20\x20\x20\x20\x20denom = 1.5\n\
         \x20\x20\x20\x20}}\n\
         \x20\x20\x20\x20accel = ((power - regen) / denom) / mass\n\
         \x20\x20\x20\x20speed = speed + accel * 0.05\n\
         \x20\x20\x20\x20if speed < 0.0 {{\n\
         \x20\x20\x20\x20\x20\x20speed = 0.0\n\
         \x20\x20\x20\x20}}\n\
         \x20\x20}}\n\
         }}\n"
    )
}
