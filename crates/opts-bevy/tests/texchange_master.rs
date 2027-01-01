//! Texchange masters (OPTS-130): a material that names a `[newtexchangemaster]` name with no file
//! of its own resolves to the master's default entry (the first one). Synthetic `chtex` text and
//! pictures only, under `CARGO_TARGET_TMPDIR`; the installed game is not read.

use opts_bevy::{ContentCache, OmsiInstall};

#[allow(dead_code)]
#[path = "texture_fallback_chain/support.rs"]
mod support;
use support::{bmp, install, load_width, write};

/// The table the vehicle load fills from the `chtex` file (`opts-world-load`, parsed in
/// `opts-omsi-vehicles/tests/texchange.rs`): `SD80_02_texchange.bmp` → its entry 0, `SD80_02.bmp`
/// (width 3). Entry 1, `SD81_02.bmp` (width 5), must not be used.
fn with_master(cache: &mut ContentCache) {
    cache
        .texchange
        .insert("sd80_02_texchange.bmp".to_owned(), "SD80_02.bmp".to_owned());
}

#[test]
fn a_master_with_no_file_resolves_to_its_default_entry() {
    let (root, tex) = install("master_default");
    write(&tex.join("SD80_02.bmp"), &bmp(3));
    write(&tex.join("SD81_02.bmp"), &bmp(5));
    let install = OmsiInstall::new(&root);
    let mut cache = ContentCache::default();
    with_master(&mut cache);
    assert_eq!(
        load_width(
            &install,
            &mut cache,
            "SD80_02_texchange.bmp",
            std::slice::from_ref(&tex)
        ),
        Some(3),
        "the master must show its default entry (the first one), not the second"
    );
    assert!(cache.stats.failures.is_empty());
}

#[test]
fn a_master_whose_entry_is_missing_falls_back_and_does_not_panic() {
    let (root, tex) = install("master_missing_entry");
    write(&tex.join("SD81_02.bmp"), &bmp(5));
    let install = OmsiInstall::new(&root);
    let mut cache = ContentCache::default();
    with_master(&mut cache);
    assert_eq!(
        load_width(
            &install,
            &mut cache,
            "SD80_02_texchange.bmp",
            std::slice::from_ref(&tex)
        ),
        None
    );
    assert_eq!(cache.stats.failures.len(), 1);
    assert!(
        cache.stats.failures[0].starts_with("texture not found: SD80_02_texchange.bmp"),
        "the report names the master the model asked for, not the entry: {:?}",
        cache.stats.failures
    );
}

#[test]
fn a_real_file_with_the_master_name_wins_over_the_master() {
    let (root, tex) = install("master_real_file");
    write(&tex.join("SD80_02_texchange.bmp"), &bmp(7));
    write(&tex.join("SD80_02.bmp"), &bmp(3));
    let install = OmsiInstall::new(&root);
    let mut cache = ContentCache::default();
    with_master(&mut cache);
    assert_eq!(
        load_width(
            &install,
            &mut cache,
            "SD80_02_texchange.bmp",
            std::slice::from_ref(&tex)
        ),
        Some(7)
    );
}

#[test]
fn a_name_that_is_not_a_master_is_unchanged() {
    let (root, tex) = install("not_master");
    write(&tex.join("SD80_02.bmp"), &bmp(3));
    let install = OmsiInstall::new(&root);
    let mut cache = ContentCache::default();
    with_master(&mut cache);
    assert_eq!(
        load_width(
            &install,
            &mut cache,
            "Other.bmp",
            std::slice::from_ref(&tex)
        ),
        None
    );
    assert_eq!(
        load_width(
            &install,
            &mut cache,
            "SD80_02.bmp",
            std::slice::from_ref(&tex)
        ),
        Some(3)
    );
}
