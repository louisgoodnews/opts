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
mod tests {
    use super::*;
    use opts_omsi::formats::map::MapTile;

    const TILE: &str = "[version]\n14\n\n\
[splineAttachement]\n0\nSceneryobjects\\Generic\\car_park.sco\n1001\n2\n4.25\n0.1\n12.5\n90\n0\n-3\n7\n140\n1\n1\n\n\nObject Nr. 5\n\n\
[splineAttachement_repeater]\n0\n17\n5\nSceneryobjects\\Generic\\car_park.sco\n1001\n0\n4.25\n0.1\n12.5\n90\n0\n-3\n7\n140\n1\n1\n1\nObject Nr. 6\n\n\
[attachObj]\n0\nSceneryobjects\\ASEAG\\Haltestelle_Linienmodul.sco\n15988\n15986\n0\n1\n90\n0\n0\n2\n396\nVaals Busstation\n\nObject Nr. 29\n";

    #[test]
    fn every_attachment_field_matches_the_parser() {
        let parsed = MapTile::from_text(TILE).unwrap();
        assert_eq!(parsed.spline_attachments.len(), 2);
        let a = &parsed.spline_attachments[1];
        let r = spline_attachment_from(a);
        assert_eq!(r.sco_file, a.sco_file);
        assert_eq!(r.id_code, a.id_code);
        assert_eq!(r.spline_index, a.spline_index);
        assert_eq!(r.lateral_m, a.lateral_m);
        assert_eq!(r.height_m, a.height_m);
        assert_eq!(r.distance_m, a.distance_m);
        assert_eq!(r.heading_deg, a.heading_deg);
        assert_eq!(
            (r.field8, r.field9, r.field12),
            (a.field8, a.field9, a.field12)
        );
        assert_eq!((r.spacing_m, r.range_m), (a.spacing_m, a.range_m));
        assert_eq!(r.repeater, a.repeater.as_ref().map(repeater_from));
        assert_eq!(r.string_vars, a.string_vars);
    }

    #[test]
    fn every_attached_object_field_matches_the_parser() {
        let parsed = MapTile::from_text(TILE).unwrap();
        assert_eq!(parsed.attached_objects.len(), 1);
        let o = &parsed.attached_objects[0];
        let r = attached_object_from(o);
        assert_eq!(r.flag, o.flag);
        assert_eq!(r.sco_file, o.sco_file);
        assert_eq!(r.id_code, o.id_code);
        assert_eq!(r.parent_id, o.parent_id);
        assert_eq!(r.attachment, o.attachment);
        assert_eq!(r.heading_deg, o.heading_deg);
        assert_eq!(r.pitch_deg, o.pitch_deg);
        assert_eq!(r.roll_deg, o.roll_deg);
        assert_eq!(r.string_vars, o.string_vars);
    }

    #[test]
    fn a_repeater_link_copies_master_and_first_instance() {
        let link = RepeaterLink {
            master_tile: -4,
            first_instance: 3,
        };
        let r = repeater_from(&link);
        assert_eq!((r.master_tile, r.first_instance), (-4, 3));
    }
}
