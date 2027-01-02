//! The element lists of a tile record, in the types the tile build consumes (M-0177 S7c1, S7c2d).
//!
//! The placed objects and splines are records (S7c2d, S7c2c). The other lists are still the
//! parser's element types: the consumers that take `MapTrafficRule`, `MapSplineAttachment` and
//! `MapAttachedObject` get them from here until those slices move them. Every conversion is
//! lossless: the tests compare the round trip with the parser.

use opts_model::{
    MapAttachedObjectRecord, MapObjectRecord, MapSplineAttachmentRecord, MapSplineInstanceRecord,
    MapTileRecord, MapTrafficRuleRecord, RuleOwnerRecord,
};
use opts_omsi::formats::map::{
    MapAttachedObject, MapSplineAttachment, MapTrafficRule, RepeaterLink, RuleOwner,
};

/// The element lists of one tile: objects as records, the other lists in the parser's types.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TileElements {
    /// The placed objects (`[object]`), as records.
    pub objects: Vec<MapObjectRecord>,
    /// The placed splines (`[spline]`), as records.
    pub splines: Vec<MapSplineInstanceRecord>,
    /// The traffic rules (`[rule]`).
    pub rules: Vec<MapTrafficRule>,
    /// The spline attachments (`[splineAttachement]`).
    pub spline_attachments: Vec<MapSplineAttachment>,
    /// The objects attached to other objects (`[attachObj]`).
    pub attached_objects: Vec<MapAttachedObject>,
}

impl TileElements {
    /// Converts the element lists of `tile` to the types the tile build consumes. The record keeps
    /// its own copy; neither is changed.
    #[must_use]
    pub fn from_record(tile: &MapTileRecord) -> Self {
        Self {
            objects: tile.objects.clone(),
            splines: tile.splines.clone(),
            rules: tile.rules.iter().map(rule_to).collect(),
            spline_attachments: tile.spline_attachments.iter().map(attachment_to).collect(),
            attached_objects: tile.attached_objects.iter().map(attached_to).collect(),
        }
    }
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
#[path = "map_tile_elements/tests/unit.rs"]
mod tests;
