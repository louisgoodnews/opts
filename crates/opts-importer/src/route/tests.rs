//! Field-by-field parity of the route copies with the parser's values (S12).

use opts_omsi::formats::{hof, timetable as tt};

use super::*;

const DEMO_HOF: &str = r#"
[name]
Demo Depot

[servicetrip]
Betriebsfahrt

[global_strings]
3
Demo_Announcements
Demo_Rollband
Demo_Sidesign

stringcount_terminus
4

[addterminus_list]
	1	Depot	DEPOT		DEPOT	DEPOT
	{ALLEX}	2	Endstation	END		END	END
[end]

stringcount_busstop
4

[addbusstop_list]
Hbf	HBF	Hauptbahnhof		Hauptbahnhof
Markt	MARKT	Marktplatz		Marktplatz
[end]

[infosystem_trip]
1001
D-H
1
10

[infosystem_busstop_list]
2
Hbf
Markt
"#;

const STOPS: &str = "---------------------------\r\nTime Table BusStopList File\r\n---------------------------\r\n\r\n[busstop]\r\nHeuvel\r\n79\r\n100\r\n5.0000000000\r\n0\r\n\r\n\r\n[busstop]\r\n\r\n58\r\n101\r\n2.0000000000\r\n0\r\n\r\n";

#[test]
fn a_depot_file_copies_every_list_and_scalar_of_the_parser() {
    let p = hof::HofFile::parse_str(DEMO_HOF).expect("parse");
    let r = hof_from_bytes(DEMO_HOF.as_bytes()).expect("copy");
    assert_eq!(r.name, p.name);
    assert_eq!(r.service_trip, p.service_trip);
    assert_eq!(r.global_strings, p.global_strings);
    assert_eq!(r.suite_directories, p.suite_directories);
    assert_eq!(r.stringcount_terminus, p.stringcount_terminus);
    assert_eq!(r.stringcount_busstop, p.stringcount_busstop);
    assert_eq!(r.termini.len(), p.termini.len());
    assert_eq!(r.busstops.len(), p.busstops.len());
    assert_eq!(r.routes.len(), p.routes.len());
    assert!(r
        .termini
        .iter()
        .zip(&p.termini)
        .all(|(a, b)| a.code == b.code
            && a.ident == b.ident
            && a.strings == b.strings
            && a.all_exit == b.all_exit));
    assert!(r
        .busstops
        .iter()
        .zip(&p.busstops)
        .all(|(a, b)| a.ident == b.ident && a.strings == b.strings));
    assert!(r
        .routes
        .iter()
        .zip(&p.routes)
        .all(|(a, b)| a.route_code == b.route_code
            && a.route_string == b.route_string
            && a.terminus_code == b.terminus_code
            && a.line_string == b.line_string
            && a.busstops == b.busstops));
}

#[test]
fn an_empty_depot_file_copies_as_the_parser_gives_it() {
    let p = hof::HofFile::parse_bytes(b"").expect("the parser accepts any bytes");
    let r = hof_from_bytes(b"").expect("the copy follows the parser");
    assert_eq!(r.termini.len(), p.termini.len());
    assert_eq!(r.routes.len(), p.routes.len());
    assert_eq!(r.name, p.name);
}

#[test]
fn the_busstop_list_copies_every_field_of_the_parser() {
    let p = tt::parse_busstops(STOPS.as_bytes());
    let r = busstops_from_bytes(STOPS.as_bytes());
    assert_eq!(r.len(), p.len());
    for (a, b) in r.iter().zip(&p) {
        assert_eq!(
            (&a.name, a.group, a.id, a.dwell_s, a.flag, &a.chrono),
            (&b.name, b.group, b.id, b.dwell_s, b.flag, &b.chrono)
        );
    }
    assert_eq!(r[0].name, "Heuvel");
    assert_eq!(r[1].name, "", "a blank name stays blank");
}

#[test]
fn a_schedule_copies_the_run_and_every_stop_of_the_parser() {
    let stops = tt::parse_busstops(STOPS.as_bytes());
    let line = tt::parse_line(TTL.as_bytes());
    let trip = tt::parse_trip(TTP.as_bytes());
    let t = tt::Timetables::from_parts(
        stops,
        vec![("11".to_string(), line)],
        vec![("11_IGA".to_string(), trip)],
    );
    let p = t.schedule("11", 0, 0).expect("schedule");
    let r = schedule_from_parsed(&p);
    assert_eq!(
        (&r.line_file, &r.tour, &r.trip, &r.title, &r.line, r.start_s),
        (&p.line_file, &p.tour, &p.trip, &p.title, &p.line, p.start_s)
    );
    assert_eq!(r.stops.len(), p.stops.len());
    for (a, b) in r.stops.iter().zip(&p.stops) {
        assert_eq!(
            (
                a.station_id,
                &a.name,
                a.arrival_s,
                a.departure_s,
                a.distance_m
            ),
            (
                b.station_id,
                &b.name,
                b.arrival_s,
                b.departure_s,
                b.distance_m
            )
        );
    }
}

const TTL: &str = "------------------------\r\nTime Table Line File\r\n------------------------\r\n\r\n[userallowed]\r\n\r\n[priority]\r\n2\r\n------------------------------------\r\n\r\n[newtour]\r\nMOFR_NORD\r\nGelenk ASEAG\r\n799\r\n\r\n------------------------------------\r\n\r\n  Dep.: 4:54:0\r\n[addtrip]\r\n11_IGA\r\n1\r\n294.000\r\n\r\n  Dep.: 5:24:0\r\n[addtrip]\r\n11_IGA\r\n0\r\n324.000\r\n";

const TTP: &str = "-----------------------\r\nTime Table Trip File\r\n-----------------------\r\n\r\n[trip]\r\n\r\nHoengen I G A\r\n11\r\n\r\n.........................\r\n        Stations\r\n.........................\r\n\r\n[station_typ2]\r\n100\r\n\r\n[station_typ2]\r\n101\r\n\r\n[station_typ2]\r\n102\r\n\r\n[station_typ2]\r\n103\r\n\r\n[station_typ2]\r\n104\r\n\r\n[profile]\r\nstandard\r\n8.000\r\n\r\n[profile_man_arr_time]\r\n0\r\n0.000\r\n[profile_man_arr_time]\r\n2\r\n2.000\r\n[profile_otherstopping]\r\n2\r\n30\r\n[profile_man_dep_time]\r\n2\r\n3.000\r\n[profile_man_arr_time]\r\n4\r\n8.000\r\n[profile]\r\nBlockverkehr\r\n10.000\r\n";
