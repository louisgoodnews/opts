//! Weather presets (`.owt`), copied from the parser's `WeatherFile` field by field into the
//! records of `opts-model`, and back where the parser's own rules must run on a copy (R3: the
//! parser's values are copied, never re-derived). The `Weather` folder is in `folder`.

use opts_model::{CloudLayer, Fog, Precip, PrecipKind, Temperature, WeatherFile, Wind};
use opts_omsi::formats::weather as parser;

use crate::ScanError;

mod folder;

pub use folder::*;

/// Parses a `.owt` with the parser and copies the result.
///
/// # Errors
/// The bytes hold none of the weather keywords (the parser's message).
pub fn weather_from_bytes(bytes: &[u8]) -> Result<WeatherFile, ScanError> {
    parser::WeatherFile::parse(bytes)
        .map(|w| weather_from_parsed(&w))
        .map_err(ScanError)
}

/// The record of a parsed preset, copied field by field.
#[must_use]
pub fn weather_from_parsed(w: &parser::WeatherFile) -> WeatherFile {
    WeatherFile {
        name: w.name.clone(),
        description: w.description.clone(),
        fog: Fog {
            visibility_m: w.fog.visibility_m,
            density: w.fog.density,
        },
        wind: Wind {
            direction_deg: w.wind.direction_deg,
            speed: w.wind.speed,
        },
        temp: Temperature {
            celsius: w.temp.celsius,
            dew_point_c: w.temp.dew_point_c,
        },
        pressure_hpa: w.pressure_hpa,
        clouds: w.clouds.as_ref().map(|c| CloudLayer {
            kind: c.kind.clone(),
            base_m: c.base_m,
        }),
        precip: Precip {
            kind: precip_kind_from_parsed(w.precip.kind),
            intensity: w.precip.intensity,
            extra: w.precip.extra,
        },
        ground_wet: w.ground_wet,
        snow: w.snow,
        snow_on_road: w.snow_on_road,
    }
}

/// The parser's preset rebuilt from its record, so the parser's own rules (names, texts) can run
/// on it. Every field of the parser's type is set from the record; nothing is derived.
#[must_use]
pub fn parsed_weather(w: &WeatherFile) -> parser::WeatherFile {
    parser::WeatherFile {
        name: w.name.clone(),
        description: w.description.clone(),
        fog: parser::Fog {
            visibility_m: w.fog.visibility_m,
            density: w.fog.density,
        },
        wind: parser::Wind {
            direction_deg: w.wind.direction_deg,
            speed: w.wind.speed,
        },
        temp: parser::Temperature {
            celsius: w.temp.celsius,
            dew_point_c: w.temp.dew_point_c,
        },
        pressure_hpa: w.pressure_hpa,
        clouds: w.clouds.as_ref().map(|c| parser::CloudLayer {
            kind: c.kind.clone(),
            base_m: c.base_m,
        }),
        precip: parser::Precip {
            kind: precip_kind_to_parsed(w.precip.kind),
            intensity: w.precip.intensity,
            extra: w.precip.extra,
        },
        ground_wet: w.ground_wet,
        snow: w.snow,
        snow_on_road: w.snow_on_road,
    }
}

/// The default preset (`#CAVOK`: clear, no wind, 15 °C), the parser's own default copied.
#[must_use]
pub fn default_weather() -> WeatherFile {
    weather_from_parsed(&parser::WeatherFile::default())
}

/// The name of a preset without the angle brackets some files use (`<Best>` → `Best`), by the
/// parser's rule run on a copy.
#[must_use]
pub fn weather_clean_name(w: &WeatherFile) -> String {
    parsed_weather(w).clean_name().to_owned()
}

/// The code of a precipitation kind as the parser numbers it (`0` dry, `1` rain, `2` snow), by
/// the parser's rule run on a copy.
#[must_use]
pub fn precip_code(k: PrecipKind) -> u8 {
    precip_kind_to_parsed(k).code()
}

fn precip_kind_from_parsed(k: parser::PrecipKind) -> PrecipKind {
    match k {
        parser::PrecipKind::None => PrecipKind::None,
        parser::PrecipKind::Rain => PrecipKind::Rain,
        parser::PrecipKind::Snow => PrecipKind::Snow,
    }
}

fn precip_kind_to_parsed(k: PrecipKind) -> parser::PrecipKind {
    match k {
        PrecipKind::None => parser::PrecipKind::None,
        PrecipKind::Rain => parser::PrecipKind::Rain,
        PrecipKind::Snow => parser::PrecipKind::Snow,
    }
}

#[cfg(test)]
#[path = "weather/tests/unit.rs"]
mod tests;
