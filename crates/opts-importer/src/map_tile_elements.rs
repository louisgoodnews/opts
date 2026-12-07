//! The element lists of a tile record in the parser's element types (M-0177 S7c1).
//!
//! This is the boundary of the tile build: the consumers that still take the parser's
//! `MapObjectInstance`, `MapSplineInstance`, `MapTrafficRule`, `MapSplineAttachment` and
//! `MapAttachedObject` get them from here. S7c2 moves each consumer to the records and removes
//! this module. Every conversion is lossless: the tests compare the round trip with the parser.

use opts_model::{
    MapAttachedObjectRecord, MapObjectRecord, MapSplineAttachmentRecord, MapSplineInstanceRecord,
    MapTileRecord, MapTrafficRuleRecord, RuleOwnerRecord,
};
use opts_omsi::formats::map::{
    MapAttachedObject, MapObjectInstance, MapSplineAttachment, MapSplineInstance, MapTrafficRule,
    RepeaterLink, RuleOwner,
};

/// The element lists of one tile, in the parser's element types.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TileElements {
    /// The placed objects (`[object]`).
    pub objects: Vec<MapObjectInstance>,
    /// The placed splines (`[spline]`).
    pub splines: Vec<MapSplineInstance>,
    /// The traffic rules (`[rule]`).
    pub rules: Vec<MapTrafficRule>,
    /// The spline attachments (`[splineAttachement]`).
    pub spline_attachments: Vec<MapSplineAttachment>,
    /// The objects attached to other objects (`[attachObj]`).
    pub attached_objects: Vec<MapAttachedObject>,
}

impl TileElements {
    /// Converts the element lists of `tile` back to the parser's types. The record keeps its own
    /// copy; neither is changed.
    #[must_use]
    pub fn from_record(tile: &MapTileRecord) -> Self {
        Self {
            objects: tile.objects.iter().map(object_to).collect(),
            splines: tile.splines.iter().map(spline_to).collect(),
            rules: tile.rules.iter().map(rule_to).collect(),
            spline_attachments: tile.spline_attachments.iter().map(attachment_to).collect(),
            attached_objects: tile.attached_objects.iter().map(attached_to).collect(),
        }
    }
}

/// A placed object in the parser's type.
fn object_to(o: &MapObjectRecord) -> MapObjectInstance {
    let mut out = MapObjectInstance {
        flag: o.flag,
        sco_file: o.sco_file.clone(),
        id_code: o.id_code,
        position: Default::default(),
        heading_deg: o.heading_deg,
        pitch_deg: o.pitch_deg,
        roll_deg: o.roll_deg,
        string_vars: o.string_vars.clone(),
    };
    out.position.x = o.position[0];
    out.position.y = o.position[1];
    out.position.z = o.position[2];
    out
}

/// A placed spline in the parser's type.
fn spline_to(s: &MapSplineInstanceRecord) -> MapSplineInstance {
    let mut out = MapSplineInstance {
        flag: s.flag,
        sli_file: s.sli_file.clone(),
        id_code: s.id_code,
        conn_id_1: s.conn_id_1,
        conn_id_2: s.conn_id_2,
        position: Default::default(),
        heading_deg: s.heading_deg,
        length_m: s.length_m,
        radius_m: s.radius_m,
        gradient_start: s.gradient_start,
        gradient_end: s.gradient_end,
        has_height_profile: s.has_height_profile,
        mirrored: s.mirrored,
        raw_params: s.raw_params.clone(),
    };
    out.position.x = s.position[0];
    out.position.y = s.position[1];
    out.position.z = s.position[2];
    out
}

/// A traffic rule in the parser's type.
fn rule_to(r: &MapTrafficRuleRecord) -> MapTrafficRule {
    MapTrafficRule {
        owner: r.owner.as_ref().map(owner_to),
        path_index: r.path_index,
        rule_type: r.rule_type.clone(),
        value: r.value,
        flag: r.flag,
    }
}

/// A rule owner in the parser's type.
fn owner_to(o: &RuleOwnerRecord) -> RuleOwner {
    match *o {
        RuleOwnerRecord::Spline { index, id_code } => RuleOwner::Spline { index, id_code },
        RuleOwnerRecord::Object { index, id_code } => RuleOwner::Object { index, id_code },
    }
}

/// A spline attachment in the parser's type.
fn attachment_to(a: &MapSplineAttachmentRecord) -> MapSplineAttachment {
    MapSplineAttachment {
        sco_file: a.sco_file.clone(),
        id_code: a.id_code,
        spline_index: a.spline_index,
        lateral_m: a.lateral_m,
        height_m: a.height_m,
        distance_m: a.distance_m,
        heading_deg: a.heading_deg,
        field8: a.field8,
        field9: a.field9,
        spacing_m: a.spacing_m,
        range_m: a.range_m,
        field12: a.field12,
        repeater: a.repeater.as_ref().map(|r| RepeaterLink {
            master_tile: r.master_tile,
            first_instance: r.first_instance,
        }),
        string_vars: a.string_vars.clone(),
    }
}

/// An object attached to another object, in the parser's type.
fn attached_to(o: &MapAttachedObjectRecord) -> MapAttachedObject {
    MapAttachedObject {
        flag: o.flag,
        sco_file: o.sco_file.clone(),
        id_code: o.id_code,
        parent_id: o.parent_id,
        attachment: o.attachment,
        heading_deg: o.heading_deg,
        pitch_deg: o.pitch_deg,
        roll_deg: o.roll_deg,
        string_vars: o.string_vars.clone(),
    }
}

#[cfg(test)]
mod tests;
