//! The texchange (`chtex`) parser (OPTS-130): blocks, the default entry and the header skip.
//! Synthetic text only; the installed files are not read.

use opts_omsi_vehicles::formats::vehicles::texchange::{parse_texchange, texchange_defaults};

const TWO_MASTERS: &str = "German header text\r\n\tskipped line\r\n\r\n[newtexchangemaster]\r\nAlpha_texchange.bmp\r\nvis_alpha\r\n\r\n[entries]\r\n2\r\nAlpha_one.bmp\r\nAlpha_two.bmp\r\n\r\n\r\n[newtexchangemaster]\r\nBeta_texchange.bmp\r\nvis_beta\r\n\r\n[entries]\r\n3\r\nBeta_one.bmp\r\nBeta_two.bmp\r\nBeta_three.bmp\r\n";

#[test]
fn every_block_is_parsed_in_file_order_and_the_header_is_skipped() {
    let masters = parse_texchange(TWO_MASTERS);
    assert_eq!(masters.len(), 2);
    assert_eq!(masters[0].name, "Alpha_texchange.bmp");
    assert_eq!(masters[0].variable, "vis_alpha");
    assert_eq!(masters[0].entries, ["Alpha_one.bmp", "Alpha_two.bmp"]);
    assert_eq!(masters[1].name, "Beta_texchange.bmp");
    assert_eq!(masters[1].entries.len(), 3);
}

#[test]
fn the_default_entry_is_the_first_one() {
    let masters = parse_texchange(TWO_MASTERS);
    assert_eq!(masters[0].default_entry(), Some("Alpha_one.bmp"));
    assert_eq!(masters[1].default_entry(), Some("Beta_one.bmp"));
}

#[test]
fn defaults_are_keyed_by_the_lower_case_master_name() {
    let defaults = texchange_defaults(TWO_MASTERS);
    assert_eq!(
        defaults,
        [
            ("alpha_texchange.bmp".to_owned(), "Alpha_one.bmp".to_owned()),
            ("beta_texchange.bmp".to_owned(), "Beta_one.bmp".to_owned()),
        ]
    );
}

#[test]
fn a_short_entry_list_keeps_the_entries_it_has() {
    let text = "[newtexchangemaster]\nGamma.bmp\nvis_g\n[entries]\n5\nG1.bmp\nG2.bmp\n";
    let masters = parse_texchange(text);
    assert_eq!(masters.len(), 1);
    assert_eq!(masters[0].entries, ["G1.bmp", "G2.bmp"]);
}

#[test]
fn a_block_without_an_entries_header_is_dropped_and_a_file_without_blocks_is_empty() {
    assert!(parse_texchange("no blocks here\n").is_empty());
    let text = "[newtexchangemaster]\nDelta.bmp\nvis_d\nnot_entries\n1\nD1.bmp\n";
    assert!(parse_texchange(text).is_empty());
    assert!(texchange_defaults("").is_empty());
}

#[test]
fn a_master_with_no_entries_has_no_default() {
    let text = "[newtexchangemaster]\nEpsilon.bmp\nvis_e\n[entries]\n0\n";
    let masters = parse_texchange(text);
    assert_eq!(masters.len(), 1);
    assert_eq!(masters[0].default_entry(), None);
    assert!(texchange_defaults(text).is_empty());
}

#[test]
fn a_model_records_each_texchanges_path_as_written() {
    use opts_omsi_vehicles::formats::vehicles::model::ModelConfig;
    let cfg =
        "[texchanges]\ntexture\\chtex_example.cfg\n\n[texchanges]\n..\\Shared\\chtex_shared.cfg\n";
    let model = ModelConfig::parse_bytes(cfg.as_bytes()).expect("parses");
    assert_eq!(
        model.texchanges,
        ["texture\\chtex_example.cfg", "..\\Shared\\chtex_shared.cfg"]
    );
}
