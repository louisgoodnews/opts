//! Parity of the hot reload checks with the parser: for each kind, the importer check accepts
//! exactly the bytes the parser accepts.

use super::*;
use opts_omsi::formats::humans::HumanProfile;
use opts_omsi::formats::map::{MapManifest, MapTerrain, MapTile};
use opts_omsi::formats::scenery::SplineProfile;
use opts_omsi::formats::vehicles::BusManifest;

const HUM: &str = "[model]\nm.cfg\n[seatheight]\n0.81\n[humangeom]\n0.04\n1.77\n[links]\n0.09\n0.00\n0.92\n0.09\n-0.03\n0.53\n0.02\n1.17\n0.18\n-0.05\n1.43\n0.44\n-0.04\n1.41\n-0.02\n1.55\n0.69\n-0.03\n1.43\n0.90\n-0.03\n1.43\n[walk_param]\n1.4\n70\n0.7\n1.0\n0.0\n[voice]\nM1\n[mass]\n0.07\n[age]\n34\n";
const BUS: &str = "[mass]\n11.5\n1.0\n2.0\n3.0\n\n[boundingbox]\n2.5\n12\n3.2\n0\n6\n1.6\n\n[schwerpunkt]\n0.95\n";

/// Inputs that are real text, a broken copy of it, and bytes that are no OMSI text at all.
fn samples() -> Vec<Vec<u8>> {
    vec![
        Vec::new(),
        b"not an omsi file at all".to_vec(),
        HUM.as_bytes().to_vec(),
        HUM.as_bytes()[..HUM.len() / 2].to_vec(),
        BUS.as_bytes().to_vec(),
        b"[mass]\nnot-a-number\n".to_vec(),
    ]
}

/// Whether the parser itself accepts `bytes` as `kind`.
fn parser_accepts(kind: CheckKind, bytes: &[u8]) -> bool {
    match kind {
        CheckKind::Tile => MapTile::parse(bytes).is_ok(),
        CheckKind::Terrain => MapTerrain::parse(bytes).is_ok(),
        CheckKind::Sli => SplineProfile::parse(bytes).is_ok(),
        CheckKind::Bus => BusManifest::parse_bytes(bytes).is_ok(),
        CheckKind::Human => HumanProfile::parse(bytes).is_ok(),
        CheckKind::MapManifest => MapManifest::parse(bytes).is_ok(),
        CheckKind::Sco | CheckKind::ModelConfig => unreachable!("outside the parity set"),
    }
}

#[test]
fn each_check_accepts_exactly_what_the_parser_accepts() {
    let kinds = [
        CheckKind::Tile,
        CheckKind::Terrain,
        CheckKind::Sli,
        CheckKind::Bus,
        CheckKind::Human,
        CheckKind::MapManifest,
    ];
    for kind in kinds {
        for bytes in samples() {
            let expected = parser_accepts(kind, &bytes);
            let got = check_bytes(kind, &bytes).is_ok();
            assert_eq!(got, expected, "{kind:?} on {} bytes", bytes.len());
        }
    }
}

#[test]
fn the_human_sample_is_accepted_and_the_empty_file_is_refused() {
    assert!(check_bytes(CheckKind::Human, HUM.as_bytes()).is_ok());
    assert!(check_bytes(CheckKind::Human, b"").is_err());
    assert!(check_bytes(CheckKind::Bus, b"").is_ok() == parser_accepts(CheckKind::Bus, b""));
}
