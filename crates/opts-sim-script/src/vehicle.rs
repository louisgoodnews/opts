//! Builds a [`ScriptEngine`] from a vehicle's `.bus` script, variable and constant lists.

use std::path::PathBuf;

use opts_model::VehicleInput;

use super::compiler::Diagnostic;
use super::load::{load_script_files, ScriptFiles};
use super::ScriptEngine;

/// Loads the scripts of a vehicle (`[script]`, `[varnamelist]`, `[stringvarnamelist]`,
/// `[constfile]`, the lists of `input`). `resolve` maps a path as written in the `.bus` to a file;
/// unresolvable or unreadable files become warnings and are skipped.
///
/// Scripts compile in `.bus` order, so `{init}`/`{frame}` blocks run in that order. For a vehicle
/// with `[scriptshare]` the caller passes the leading unit's input instead. A caller that holds a
/// `.bus` manifest converts it with `opts_importer::bus::vehicle_input_from_manifest`.
pub fn load_vehicle_scripts(
    input: &VehicleInput,
    resolve: impl FnMut(&str) -> Option<PathBuf>,
) -> (ScriptEngine, Vec<Diagnostic>) {
    let (engine, diags, _) = load_script_files(
        ScriptFiles {
            scripts: &input.scripts,
            varnamelists: &input.varnamelists,
            stringvarnamelists: &input.stringvarnamelists,
            constfiles: &input.constfiles,
        },
        resolve,
    );
    (engine, diags)
}
