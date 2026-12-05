//! Unit tests of `source.rs`, split by concern: road lanes, traffic rules and object paths.

mod objects;
mod roads;
mod rules;

use glam::{DVec2, Vec3};
use opts_traffic::graph::{ConnectParams, LaneGraph};
use opts_traffic::input::{
    ObjectInput, RuleInput, RuleKind, RuleOwner, ScoPathInput, SplineInput, SplinePathInput,
    TileInput,
};
use opts_traffic::source::{segments_from_tile, tile_origin, PathSource};
use opts_types::TileGrid;

struct Fixed {
    sli: Vec<SplinePathInput>,
    sco: Vec<ScoPathInput>,
}

impl PathSource for Fixed {
    fn sli_paths(&mut self, _: &str) -> Option<&[SplinePathInput]> {
        Some(&self.sli)
    }
    fn sco_paths(&mut self, _: &str) -> Option<&[ScoPathInput]> {
        Some(&self.sco)
    }
}

fn spline_path(offset_x: f32, direction: u32) -> SplinePathInput {
    SplinePathInput {
        path_type: 0,
        offset_x,
        offset_z: 0.0,
        width: 2.5,
        direction,
    }
}

fn spline(y: f32, len: f32) -> SplineInput {
    SplineInput {
        sli_file: "road.sli".into(),
        id_code: 7,
        position: Vec3::new(0.0, y, 0.0),
        heading_deg: 0.0,
        length_m: len,
        radius_m: 0.0,
        gradient_start: 0.0,
        gradient_end: 0.0,
        mirrored: false,
        rise: None,
    }
}

/// The kind of an OMSI rule name (`[rule]` records in the tile).
fn kind_of(name: &str) -> Option<RuleKind> {
    Some(match name {
        "trafficdensity" => RuleKind::TrafficDensity,
        "speedlimit" => RuleKind::SpeedLimit,
        "priority" => RuleKind::Priority,
        "trucks" => RuleKind::Trucks,
        "overtaking_prohib" => RuleKind::OvertakingProhibited,
        _ => return None,
    })
}

fn sco_path(x: f32, y: f32) -> ScoPathInput {
    ScoPathInput {
        start: Vec3::new(x, y, 0.0),
        heading_deg: 0.0,
        radius_m: -999.99,
        length_m: 20.0,
        slope_start: 0.0,
        slope_end: 0.0,
        path_type: 0,
        width_m: 2.5,
        direction: 0,
        extra: None,
        traffic_light_index: None,
    }
}

/// End of a placed spline's centre line by the mesh formula (`opts_bevy::scenery::spline_pose`).
fn mesh_end(s: &SplineInput) -> DVec2 {
    let (r, l) = (f64::from(s.radius_m), f64::from(s.length_m));
    let phi = f64::from(s.heading_deg).to_radians();
    let h = phi + l / r;
    DVec2::new(
        f64::from(s.position.x) - r * (h.cos() - phi.cos()),
        f64::from(s.position.y) + r * (h.sin() - phi.sin()),
    )
}
