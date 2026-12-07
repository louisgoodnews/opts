//! The `Weather` folder read through the importer equals the parser's read, field by field, and
//! names follow the parser's language fallbacks for a plain language code (S10).

use std::path::{Path, PathBuf};

use opts_importer::weather::{
    preset_description, preset_name, weather_folder_from_parsed, weather_folder_from_root,
};
use opts_model::{CloudCover, WeatherFolder};
use opts_omsi::formats::weather as parser;

const STORM: &str = "[name]\nSturm\n\n[description]\nEin Sturm.\n[end]\n\n[fog]\n700.0\n0.5\n\n[wind]\n209\n18.9\n\n[temp]\n9\n9\n\n[press]\n1013\n\n[clouds]\nCumulus 3\n200\n\n[precip]\n1\n132\n0\n-2\n0\n\n[groundwet]\n30.6\n255\n0\n";
const CLOUDS: &str = "Erklaerung auf Deutsch\n\n[cloudtype]\nCumulus 3\nCumulus3.dds\n200\nsct\n\n[cloudtype]\nOvercast 1\nOvc.dds\n500\novc\n";

/// A fresh `<root>/Weather` below the target temp directory of this crate.
fn install_root(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("weather-folder")
        .join(name);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("Weather")).unwrap();
    root
}

fn write(root: &Path, file: &str, text: &str) {
    std::fs::write(root.join("Weather").join(file), text).unwrap();
}

#[test]
fn the_folder_copies_the_parsers_read_field_by_field() {
    let root = install_root("parity");
    write(&root, "Sturm.owt", STORM);
    write(
        &root,
        "Sturm_DEU.dsc",
        "[name]\nSturm DE\n\n[description]\nBeschr.\n[end]\n",
    );
    write(
        &root,
        "Sturm_ENG.dsc",
        "[name]\nSturm EN\n\n[description]\nDesc.\n[end]\n",
    );
    write(&root, "clouds.cfg", CLOUDS);

    let imported = weather_folder_from_root(&root).unwrap();
    let parsed = parser::WeatherFolder::read(&root.join("Weather")).unwrap();
    assert_eq!(imported, weather_folder_from_parsed(&parsed));

    assert_eq!(imported.presets.len(), 1);
    let p = &imported.presets[0];
    assert_eq!(p.id, "Sturm");
    assert_eq!(p.weather.fog.visibility_m, 700.0);
    assert_eq!(p.texts["DEU"].name, "Sturm DE");
    assert_eq!(p.texts["ENG"].description, "Desc.");
}

#[test]
fn the_cloud_catalogue_copies_in_file_order() {
    let root = install_root("clouds");
    write(&root, "clouds.cfg", CLOUDS);
    let f = weather_folder_from_root(&root).unwrap();
    let clouds = &f.clouds.0;
    assert_eq!(clouds.len(), 2);
    assert_eq!(
        (clouds[0].name.as_str(), clouds[0].texture.as_str()),
        ("Cumulus 3", "Cumulus3.dds")
    );
    assert_eq!(
        (clouds[0].size_m, clouds[0].cover),
        (200.0, CloudCover::Scattered)
    );
    assert_eq!(clouds[1].cover, CloudCover::Overcast);
}

#[test]
fn names_and_descriptions_follow_the_parsers_fallbacks() {
    let root = install_root("names");
    write(&root, "Sturm.owt", STORM);
    write(
        &root,
        "Sturm_DEU.dsc",
        "[name]\nSturm DE\n\n[description]\nBeschr.\n[end]\n",
    );
    write(
        &root,
        "Sturm_ENG.dsc",
        "[name]\nSturm EN\n\n[description]\nDesc.\n[end]\n",
    );
    let f: WeatherFolder = weather_folder_from_root(&root).unwrap();
    let p = &f.presets[0];
    assert_eq!(preset_name(p, Some("DEU")), "Sturm DE");
    assert_eq!(preset_description(p, Some("DEU")), "Beschr.");
    // A language without a `.dsc` falls back to English, then with no language to English too.
    assert_eq!(preset_name(p, Some("FRA")), "Sturm EN");
    assert_eq!(preset_name(p, None), "Sturm EN");
}

#[test]
fn a_missing_weather_folder_is_an_error() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("weather-folder")
        .join("absent");
    assert!(weather_folder_from_root(&root).is_err());
}
