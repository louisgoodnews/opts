//! The `Weather` folder of an install: the presets with their `.dsc` texts and the cloud
//! catalogue, read by the parser from `<root>/Weather` and copied into records. The root is a
//! plain input; the language for names and descriptions is a plain input too (a code such as
//! `DEU`, from the caller's own locale mapping), so nothing is read from a global.

use std::collections::BTreeMap;
use std::path::Path;

use opts_model::{CloudCover, CloudType, CloudTypes, PresetFile, WeatherFolder, WeatherText};
use opts_omsi::formats::weather as parser;

use super::{parsed_weather, weather_from_parsed};
use crate::ScanError;

/// Reads `<root>/Weather` with the parser and copies the presets and the cloud catalogue.
///
/// # Errors
/// The `Weather` folder cannot be listed (the parser's message).
pub fn weather_folder_from_root(root: &Path) -> Result<WeatherFolder, ScanError> {
    weather_folder_from_dir(&root.join("Weather"))
}

/// Reads a `Weather` folder the caller has already located (for example with a case-insensitive
/// install lookup), with the parser, and copies the presets and the cloud catalogue.
///
/// # Errors
/// The folder cannot be listed (the parser's message).
pub fn weather_folder_from_dir(dir: &Path) -> Result<WeatherFolder, ScanError> {
    parser::WeatherFolder::read(dir)
        .map(|f| weather_folder_from_parsed(&f))
        .map_err(ScanError)
}

/// The cloud type with this name (case-insensitive, as the parser finds it), copied; `None`
/// when the catalogue has no such type. The parser's lookup runs on a copy.
#[must_use]
pub fn cloud_type_find(clouds: &CloudTypes, name: &str) -> Option<CloudType> {
    let parsed = parser::CloudTypes(clouds.0.iter().map(cloud_to_parsed).collect());
    parsed.find(name).map(cloud_from_parsed)
}

/// The record of a parsed folder, copied field by field.
#[must_use]
pub fn weather_folder_from_parsed(f: &parser::WeatherFolder) -> WeatherFolder {
    WeatherFolder {
        presets: f.presets.iter().map(preset_from_parsed).collect(),
        clouds: CloudTypes(f.clouds.0.iter().map(cloud_from_parsed).collect()),
    }
}

/// The name of a preset for a language code (`DEU`, `ENG`, …), or `None` for the parser's
/// fallbacks: English, then the `.owt`'s own name, then the id. The parser's rule runs on a copy.
#[must_use]
pub fn preset_name(p: &PresetFile, language: Option<&str>) -> String {
    parsed_preset(p).name(language)
}

/// The description of a preset for a language code, with the same fallbacks as [`preset_name`].
#[must_use]
pub fn preset_description(p: &PresetFile, language: Option<&str>) -> String {
    parsed_preset(p).description(language)
}

fn preset_from_parsed(p: &parser::PresetFile) -> PresetFile {
    PresetFile {
        id: p.id.clone(),
        weather: weather_from_parsed(&p.weather),
        texts: p
            .texts
            .iter()
            .map(|(lang, t)| {
                (
                    lang.clone(),
                    WeatherText {
                        name: t.name.clone(),
                        description: t.description.clone(),
                    },
                )
            })
            .collect::<BTreeMap<_, _>>(),
    }
}

fn parsed_preset(p: &PresetFile) -> parser::PresetFile {
    parser::PresetFile {
        id: p.id.clone(),
        weather: parsed_weather(&p.weather),
        texts: p
            .texts
            .iter()
            .map(|(lang, t)| {
                (
                    lang.clone(),
                    parser::WeatherText {
                        name: t.name.clone(),
                        description: t.description.clone(),
                    },
                )
            })
            .collect(),
    }
}

fn cloud_from_parsed(c: &parser::CloudType) -> CloudType {
    CloudType {
        name: c.name.clone(),
        texture: c.texture.clone(),
        size_m: c.size_m,
        cover: match c.cover {
            parser::CloudCover::Scattered => CloudCover::Scattered,
            parser::CloudCover::Overcast => CloudCover::Overcast,
        },
    }
}

fn cloud_to_parsed(c: &CloudType) -> parser::CloudType {
    parser::CloudType {
        name: c.name.clone(),
        texture: c.texture.clone(),
        size_m: c.size_m,
        cover: match c.cover {
            CloudCover::Scattered => parser::CloudCover::Scattered,
            CloudCover::Overcast => parser::CloudCover::Overcast,
        },
    }
}
