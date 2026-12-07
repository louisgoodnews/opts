//! Field-by-field parity of the preset copies with the parser's values (S10).

use super::*;

const STORM: &str = "[name]\nSturm\n\n[description]\nEin Sturm.\nZweite Zeile.\n[end]\n\n[fog]\n700.0\n0.5\n\n[wind]\n209\n18.9\n\n[temp]\n9\n9\n\n[press]\n1013\n\n[clouds]\nCumulus 3\n200\n\n[precip]\n1\n132\n0\n-2\n0\n\n[groundwet]\n30.6\n255\n0\n";

fn parsed(text: &str) -> parser::WeatherFile {
    parser::WeatherFile::parse(text.as_bytes()).unwrap()
}

#[test]
fn a_preset_copies_every_field_of_the_parser() {
    let p = parsed(STORM);
    let r = weather_from_bytes(STORM.as_bytes()).unwrap();
    assert_eq!(r.name, p.name);
    assert_eq!(r.description, p.description);
    assert_eq!(
        (r.fog.visibility_m, r.fog.density),
        (p.fog.visibility_m, p.fog.density)
    );
    assert_eq!(
        (r.wind.direction_deg, r.wind.speed),
        (p.wind.direction_deg, p.wind.speed)
    );
    assert_eq!(
        (r.temp.celsius, r.temp.dew_point_c),
        (p.temp.celsius, p.temp.dew_point_c)
    );
    assert_eq!(r.pressure_hpa, p.pressure_hpa);
    let (c, pc) = (r.clouds.as_ref().unwrap(), p.clouds.as_ref().unwrap());
    assert_eq!((c.kind.as_str(), c.base_m), (pc.kind.as_str(), pc.base_m));
    assert_eq!(r.precip.kind, PrecipKind::Rain);
    assert_eq!(
        (r.precip.intensity, r.precip.extra),
        (p.precip.intensity, p.precip.extra)
    );
    assert_eq!(r.ground_wet, p.ground_wet);
    assert_eq!((r.snow, r.snow_on_road), (p.snow, p.snow_on_road));
}

#[test]
fn the_back_copy_rebuilds_the_parsers_value() {
    let r = weather_from_bytes(STORM.as_bytes()).unwrap();
    assert_eq!(parsed_weather(&r), parsed(STORM));
}

#[test]
fn no_clouds_snow_and_precip_kinds_copy_as_parsed() {
    let text =
        "[fog]\n75,5\n1\n[clouds]\n-1\n50\n[precip]\n2\n32\n0\n0\n0\n[snow]\n\n[snowOnRoad]\n";
    let r = weather_from_bytes(text.as_bytes()).unwrap();
    let p = parsed(text);
    assert_eq!(r.fog.visibility_m, p.fog.visibility_m);
    assert!(r.clouds.is_none() && p.clouds.is_none());
    assert_eq!(r.precip.kind, PrecipKind::Snow);
    assert_eq!(r.precip.intensity, 32.0);
    assert!(r.snow && r.snow_on_road);
    assert_eq!(parsed_weather(&r), p);
}

#[test]
fn a_file_without_weather_keywords_is_the_parsers_error() {
    let err = weather_from_bytes(b"just text\n").unwrap_err();
    assert_eq!(
        err.0,
        parser::WeatherFile::parse(b"just text\n").unwrap_err()
    );
}
