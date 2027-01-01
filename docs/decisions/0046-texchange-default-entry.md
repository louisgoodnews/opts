# 0046: A texchange master with no variable value in scope shows its first entry; the masters are resolved at vehicle load

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | agent `agent/iss-130-texchange`, on the install's `chtex` files and saved map states (read-only), with the tests in `crates/opts-bevy/tests/texchange_master.rs` |
| **Scope** | `opts-omsi-vehicles` (`formats/vehicles/texchange.rs`, `[texchanges]`), `opts-bevy` (`model/texture_load/texchange.rs`), `opts-world-load` (`vehicle/texchange.rs`), `docs/src/formats/text/texchange.md`; OPTS-130; corrects the `zielband1` part of [0041](0041-missing-texture-texchange-masters.md) |

## Context

[0041](0041-missing-texture-texchange-masters.md) found that `SD80_02_texchange.bmp` and the band names are texchange masters, not files, and left the selection rule open. A master is shown by a script variable; OPTS does not evaluate variables at load time, so the loader needs one fixed entry per master.

## Decision

1. **Selection rule.** A master with no variable value in scope shows **entry 0**, the first entry in its block of the `chtex` file. Evidence (in our own words; file pointers in [texchange.md](../src/formats/text/texchange.md)):
   - the master for `SD80_02` lists `SD80_02.bmp` first and the `SD81-82_02` master lists `SD81-82_02.bmp` first, so each master's first entry is the picture of its own model (inference);
   - in the saved map states the variable sits at 0, so a variable no script has set selects entry 0 (observed);
   - the header describes the variable as an integer index, and entry 0 is the index 0 (documented in the file).
   The mapping of values 1 and up is not verified and is not used. It is left open in the format page.
2. **Resolution order** in the texture lookup: a file with the name the material asks for wins; else, if the name is a master in the vehicle's table, its entry 0 is looked up as a file; else the existing lookup and the material-colour fallback. A master whose entry 0 is missing is reported under the name the model asked for (`texture not found: <master>`), and the load continues without a panic.
3. **Table scope.** The master table is built from the `[texchanges]` files of the vehicle being loaded and stored on the loader cache (like `texture_replacements`); it is replaced at each vehicle load.
4. **`zielband2.bmp` stays missing content.** No `chtex` file in the install defines it, and no fallback is added.
5. **`zielband1.bmp` is not a master either. Correction to 0041.** Decision 0041 counted `zielband1.bmp` with the `linienband` masters. A search of every `.cfg` under `Vehicles/` finds `zielband1` only in model files (`model_SD80.cfg` lines 3658 and 3663), and the chtex file that model reaches (`chtex_rollband.cfg`, named by `[texchanges]` at line 3575) does not list it. It is missing install content for this model, like `zielband2`. Its `[matl_freetex]` line (3663) is not checked here. 0041's classification of the other names (`SD80_02_texchange.bmp`, `linienband1..3`) stands. The MI-0016 row correction stays with the registry owner, as 0041 says.
6. **Milestone.** OPTS-130 is assigned to [M-0120](../src/roadmap/phase-12/M-0120.md) (Material Overlays and Light Maps, in progress). It is the closest fit: M-0120 owns vehicle `[matl_change]` texture swaps, which are open there. It is not the same mechanism: a master is a texture name resolved through a chtex file, and M-0120's open question (the index semantics of `[matl_change]`) is untouched. If the owner prefers another milestone, only the ISS file and the BOARD line change.

## Consequences

- The masters that the MAN SD80/SD81 family and the band masters name now load their entry 0 picture (test `a_master_with_no_file_resolves_to_its_default_entry`).
- Variable-driven swaps are still not applied: every master shows entry 0 at all times. That is a visual gap, and it is the open part of OPTS-130.
- The `[texchanges]` path is resolved with the same install lookup as other vehicle paths; a missing chtex file is reported as a failure.
