//! The map's files as the traffic crate reads them: case-insensitive lookup and path sources.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use opts_core::formats::scenery::{SceneryObject, SplineProfile};
use opts_traffic::input::{LightGroupInput, ScoPathInput, SplinePathInput};
use opts_traffic::PathSource;

use opts_world_load::omsi_input::{light_groups, sco_paths, spline_paths};

pub(crate) fn find_ci(base: &Path, rel: &str) -> Option<PathBuf> {
    let mut cur = base.to_path_buf();
    for part in rel.split(['\\', '/']).filter(|p| !p.is_empty()) {
        let hit = std::fs::read_dir(&cur)
            .ok()?
            .flatten()
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(part))?;
        cur = hit.path();
    }
    Some(cur)
}

/// The paths and light groups of one `.sco` object.
type SceneryPlain = (Vec<ScoPathInput>, Vec<LightGroupInput>);

pub(crate) struct Files {
    pub(crate) root: PathBuf,
    pub(crate) sli: HashMap<String, Option<Vec<SplinePathInput>>>,
    pub(crate) sco: HashMap<String, Option<SceneryPlain>>,
}

impl Files {
    /// The `.sco` object `f` as its path and light records, read once.
    fn sco_entry(&mut self, f: &str) -> Option<&SceneryPlain> {
        let root = &self.root;
        self.sco
            .entry(f.to_owned())
            .or_insert_with(|| {
                let bytes = std::fs::read(find_ci(root, f)?).ok()?;
                SceneryObject::parse(&bytes)
                    .ok()
                    .map(|o| (sco_paths(&o.paths), light_groups(&o.traffic_light_groups)))
            })
            .as_ref()
    }
}

impl PathSource for Files {
    fn sli_paths(&mut self, f: &str) -> Option<&[SplinePathInput]> {
        let root = &self.root;
        self.sli
            .entry(f.to_owned())
            .or_insert_with(|| {
                let bytes = std::fs::read(find_ci(root, f)?).ok()?;
                SplineProfile::parse(&bytes)
                    .ok()
                    .map(|p| spline_paths(&p.paths))
            })
            .as_deref()
    }

    fn sco_paths(&mut self, f: &str) -> Option<&[ScoPathInput]> {
        self.sco_entry(f).map(|e| e.0.as_slice())
    }

    fn sco_lights(&mut self, f: &str) -> Option<&[LightGroupInput]> {
        self.sco_entry(f).map(|e| e.1.as_slice())
    }
}

pub(crate) fn read(map: &Path, name: &str) -> Option<Vec<u8>> {
    std::fs::read(find_ci(map, name)?).ok()
}
