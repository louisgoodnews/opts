//! Field-by-field parity of the `TTData` tree copies with the parser's values (S12).

use std::path::Path;

use opts_omsi::formats::timetable as tt;

use super::*;

const LINKS: &str = "---------------------------\r\nTime Table StnLinkList File\r\n---------------------------\r\n\r\nPonttor ==> Bushof\r\n\r\n[StnLink]\r\n600.0000000000\r\n100\r\n101\r\n1.1300000000\r\n4.0600000000\r\n87.0000000000\r\n64.8000000000\r\n0\r\n1\r\n\r\n   0:\r\n[StnLink_entry]\r\n17754\r\n0\r\n7\r\n400.0000000000\r\n-1\r\n0\r\n0\r\n\r\n   1:\r\n[StnLink_entry]\r\n17753\r\n0\r\n7\r\n200.0000000000\r\n-1\r\n0\r\n0\r\n";

const TTL: &str = "------------------------\r\nTime Table Line File\r\n------------------------\r\n\r\n[userallowed]\r\n\r\n[priority]\r\n2\r\n------------------------------------\r\n\r\n[newtour]\r\nMOFR_NORD\r\nGelenk ASEAG\r\n799\r\n\r\n------------------------------------\r\n\r\n  Dep.: 4:54:0\r\n[addtrip]\r\n11_IGA\r\n1\r\n294.000\r\n\r\n  Dep.: 5:24:0\r\n[addtrip]\r\n11_IGA\r\n0\r\n324.000\r\n";

const TTP: &str = "-----------------------\r\nTime Table Trip File\r\n-----------------------\r\n\r\n[trip]\r\n\r\nHoengen I G A\r\n11\r\n\r\n.........................\r\n        Stations\r\n.........................\r\n\r\n[station_typ2]\r\n100\r\n\r\n[station_typ2]\r\n101\r\n\r\n[station_typ2]\r\n102\r\n\r\n[profile]\r\nstandard\r\n8.000\r\n\r\n[profile_man_arr_time]\r\n0\r\n0.000\r\n[profile_man_arr_time]\r\n2\r\n2.000\r\n[profile_otherstopping]\r\n2\r\n30\r\n[profile_man_dep_time]\r\n2\r\n3.000\r\n[profile]\r\nBlockverkehr\r\n10.000\r\n";

const TRACK: &str = "[track_entry]\r\n7\r\n0\r\n92\r\n41\r\n400.0\r\n0\r\n";

fn sample() -> tt::Timetables {
    let stops =
        tt::parse_busstops(b"---\r\n\r\n[busstop]\r\nHeuvel\r\n79\r\n100\r\n5.0\r\n0\r\n\r\n");
    let line = tt::parse_line(TTL.as_bytes());
    let trip = tt::parse_trip(TTP.as_bytes());
    tt::Timetables::from_parts(
        stops,
        vec![("11".to_string(), line)],
        vec![("11_IGA".to_string(), trip)],
    )
    .with_links(tt::parse_stn_links(LINKS.as_bytes()))
}

#[test]
fn the_tree_copies_every_list_of_the_parser() {
    let p = sample();
    let r = timetables_from_parsed(&p);
    assert_eq!(r.stops.len(), p.stops.len());
    assert_eq!(r.lines.len(), p.lines.len());
    assert_eq!(r.lines[0].0, "11");
    assert_eq!(r.trips.len(), p.trip_files().len());
    assert_eq!(r.trips[0].0, "11_iga");
    assert_eq!(r.links.len(), p.links.len());
    assert!(r.tracks.is_empty(), "no track folder was read");
}

#[test]
fn a_line_copies_its_tours_and_runs_field_by_field() {
    let p = tt::parse_line(TTL.as_bytes());
    let r = line_from_parsed(&p);
    assert_eq!((r.priority, r.user_allowed), (p.priority, p.user_allowed));
    assert_eq!(r.tours.len(), p.tours.len());
    let (a, b) = (&r.tours[0], &p.tours[0]);
    assert_eq!(
        (&a.name, &a.vehicle_group, a.number),
        (&b.name, &b.vehicle_group, b.number)
    );
    assert_eq!(a.trips.len(), b.trips.len());
    for (x, y) in a.trips.iter().zip(&b.trips) {
        assert_eq!(
            (&x.trip, x.profile, x.start_min),
            (&y.trip, y.profile, y.start_min)
        );
    }
}

#[test]
fn a_trip_copies_its_stations_and_profiles_field_by_field() {
    let p = tt::parse_trip(TTP.as_bytes());
    let r = trip_from_parsed(&p);
    assert_eq!((&r.name, &r.title, &r.line), (&p.name, &p.title, &p.line));
    assert_eq!(r.stations.len(), p.stations.len());
    for (x, y) in r.stations.iter().zip(&p.stations) {
        assert_eq!((x.id, &x.name, x.legacy), (y.id, &y.name, y.legacy));
    }
    assert_eq!(r.profiles.len(), p.profiles.len());
    for (x, y) in r.profiles.iter().zip(&p.profiles) {
        assert_eq!(
            (
                &x.name,
                x.total_min,
                &x.arrival_min,
                &x.departure_min,
                &x.other_stopping
            ),
            (
                &y.name,
                y.total_min,
                &y.arrival_min,
                &y.departure_min,
                &y.other_stopping
            )
        );
    }
}

#[test]
fn a_link_copies_its_pieces_field_by_field() {
    let p = tt::parse_stn_links(LINKS.as_bytes());
    let r: Vec<_> = p.iter().map(link_from_parsed).collect();
    assert_eq!(r.len(), p.len());
    let (a, b) = (&r[0], &p[0]);
    assert_eq!(
        (
            &a.from_name,
            &a.to_name,
            a.length_m,
            a.from_id,
            a.to_id,
            a.from_a,
            a.to_a
        ),
        (
            &b.from_name,
            &b.to_name,
            b.length_m,
            b.from_id,
            b.to_id,
            b.from_a,
            b.to_a
        )
    );
    assert_eq!(
        (a.from_b, a.to_b, a.flag, a.last_entry, a.entries.len()),
        (b.from_b, b.to_b, b.flag, b.last_entry, b.entries.len())
    );
    for (x, y) in a.entries.iter().zip(&b.entries) {
        assert_eq!(
            (x.id, x.b, x.c, x.length_m, x.d, x.e, x.f),
            (y.id, y.b, y.c, y.length_m, y.d, y.e, y.f)
        );
    }
}

#[test]
fn a_track_entry_copies_its_values() {
    let p = tt::parse_track(TRACK.as_bytes());
    assert!(!p.is_empty(), "the fixture has one entry");
    let r = track_entry_from_parsed(&p[0]);
    assert_eq!((r.id, r.values), (p[0].id, p[0].values));
}

#[test]
fn a_missing_folder_copies_as_empty_timetables() {
    let r = timetables_from_dir(Path::new("no-such-ttdata-folder"));
    assert!(r.stops.is_empty() && r.lines.is_empty() && r.trips.is_empty() && r.links.is_empty());
}
