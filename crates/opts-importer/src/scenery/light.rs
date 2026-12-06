//! Light effects of a scenery object: `[light_enh]` and `[light_enh_2]`, copied from the parser's
//! `ScoLight`. The same copy serves the lights of a vehicle model.

use opts_model::SceneryLightRecord;
use opts_omsi::formats::scenery::ScoLight;

/// One light effect of the parser, as the native record (the values are copied field by field).
#[must_use]
pub fn light_from_sco(l: &ScoLight) -> SceneryLightRecord {
    SceneryLightRecord {
        position: l.position.to_array(),
        direction: l.direction.to_array(),
        color: l.color,
        size_m: l.size_m,
        variable: l.variable.clone(),
        factor: l.factor,
        omni: l.omni,
        cone_inner_deg: l.cone_inner_deg,
        cone_outer_deg: l.cone_outer_deg,
        time_const_s: l.time_const_s,
        volumetric_cone: l.volumetric_cone,
        bitmap: l.bitmap.clone(),
        after_mesh: l.after_mesh,
        lod_threshold: l.lod_threshold,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use opts_omsi::formats::scenery::SceneryObject;

    /// One `[light_enh]` and one `[light_enh_2]` (an omni-less, volumetric cone with a bitmap).
    const LIGHTS: &str = "[light_enh]\n1\n2\n3\n255\n128\n0\n0.5\nlamp_var\n\
        [light_enh_2]\n0\n1\n0.5\n0\n0\n1\n0\n0\n1\n0\n0\n255\n200\n100\n0.3\n20\n40\n\
        lamp_var\n1.5\n0\n0\n1\n0.8\n";

    #[test]
    fn every_light_effect_equals_the_parser_value() {
        let sco = SceneryObject::parse(LIGHTS.as_bytes()).unwrap();
        assert_eq!(sco.lights.len(), 2);
        for want in &sco.lights {
            let got = light_from_sco(want);
            assert_eq!(got.position, want.position.to_array());
            assert_eq!(got.direction, want.direction.to_array());
            assert_eq!(got.color, want.color);
            assert_eq!(got.size_m, want.size_m);
            assert_eq!(got.variable, want.variable);
            assert_eq!(got.factor, want.factor);
            assert_eq!(got.omni, want.omni);
            assert_eq!(got.cone_inner_deg, want.cone_inner_deg);
            assert_eq!(got.cone_outer_deg, want.cone_outer_deg);
            assert_eq!(got.time_const_s, want.time_const_s);
            assert_eq!(got.volumetric_cone, want.volumetric_cone);
            assert_eq!(got.bitmap, want.bitmap);
            assert_eq!(got.after_mesh, want.after_mesh);
            assert_eq!(got.lod_threshold, want.lod_threshold);
        }
    }

    #[test]
    fn the_second_light_keeps_its_cone_and_bitmap() {
        let sco = SceneryObject::parse(LIGHTS.as_bytes()).unwrap();
        let second = light_from_sco(&sco.lights[1]);
        assert!(!second.omni);
        assert!(second.volumetric_cone);
        assert_eq!(second.bitmap, "");
        assert_eq!(second.variable, "lamp_var");
    }
}
