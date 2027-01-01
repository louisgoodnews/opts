//! The spline attachments and attached objects of a map tile (M-0177 S6b3): copies the parser's
//! `[splineAttachement*]` and `[attachObj]` fields into the `opts-model` records, field by field.

use opts_model::{MapAttachedObjectRecord, MapSplineAttachmentRecord, RepeaterLinkRecord};
use opts_omsi::formats::map::{MapAttachedObject, MapSplineAttachment, RepeaterLink};

/// Copies one parsed spline attachment into the record.
#[must_use]
pub fn spline_attachment_from(a: &MapSplineAttachment) -> MapSplineAttachmentRecord {
    MapSplineAttachmentRecord {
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
        repeater: a.repeater.as_ref().map(repeater_from),
        string_vars: a.string_vars.clone(),
    }
}

/// Copies a repeater link: the master tile and the first instance.
#[must_use]
pub fn repeater_from(r: &RepeaterLink) -> RepeaterLinkRecord {
    RepeaterLinkRecord {
        master_tile: r.master_tile,
        first_instance: r.first_instance,
    }
}

/// Copies one parsed object placed on an attachment point into the record.
#[must_use]
pub fn attached_object_from(o: &MapAttachedObject) -> MapAttachedObjectRecord {
    MapAttachedObjectRecord {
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
#[path = "map_tile_attach/tests/unit.rs"]
mod tests;
