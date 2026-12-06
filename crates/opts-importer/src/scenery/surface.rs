//! The base surface of a `[crossing_heightdeformation]` object: the parser's `BaseSurface`, copied
//! as plain triangles. The caller reads the base mesh; the record never does (R1).

use opts_model::BaseSurfaceRecord;
use opts_omsi::formats::scenery::BaseSurface;

/// The triangles of a parsed base surface, as the native record (in mesh axes, in mesh order).
#[must_use]
pub fn base_surface_from_parsed(s: &BaseSurface) -> BaseSurfaceRecord {
    BaseSurfaceRecord {
        triangles: s
            .triangles()
            .iter()
            .map(|t| t.map(|v| v.to_array()))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use opts_omsi::formats::scenery::{BaseSurface, SceneryObject};

    #[test]
    fn an_empty_base_yields_an_empty_record() {
        let r = base_surface_from_parsed(&BaseSurface::from_meshes(&[]));
        assert!(r.is_empty());
    }

    #[test]
    fn triangles_equal_the_parser_triangles() {
        // The parser's `Vec3` is named through a parsed light position (the importer has no
        // `glam` dependency); the triangle is three multiples of that point.
        let sco = SceneryObject::parse(b"[light_enh]\n1\n2\n3\n255\n128\n0\n0.5\nlamp\n").unwrap();
        let p = sco.lights[0].position;
        let parsed = BaseSurface::from_triangles(vec![[p, p * 2.0, p * 3.0]]);
        let r = base_surface_from_parsed(&parsed);
        assert_eq!(
            r.triangles,
            vec![[p.to_array(), (p * 2.0).to_array(), (p * 3.0).to_array()]]
        );
        assert!(!r.is_empty());
    }
}
