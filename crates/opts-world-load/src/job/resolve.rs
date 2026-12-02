//! Resolving map folder, OMSI installation root, vehicle file and driver character for a session.

use super::*;

/// The map folder: the given path, else the catalogue's or the typed name looked up under `maps`.
fn resolve_map_dir(
    req: &SessionRequest<'_>,
    catalogue: Option<&GameCatalogue>,
    install: &OmsiInstall,
    root: &Path,
) -> Result<PathBuf, String> {
    Ok(match req.map_path {
        Some(p) => p.to_path_buf(),
        None => {
            let id = catalogue
                .and_then(|c| {
                    c.maps.iter().find(|m| {
                        m.id == req.selected_map
                            || m.name == req.selected_map
                            || m.friendly_name == req.selected_map
                    })
                })
                .map_or(req.selected_map, |m| m.id.as_str());
            install.find_in(&root.join("maps"), id).ok_or_else(|| {
                format!(
                    "map folder '{id}' not found under {}",
                    root.join("maps").display()
                )
            })?
        }
    })
}

/// The `.bus` file of the chosen vehicle: the given path, none without a vehicle, else the
/// catalogue's marker or a search of the installation.
fn resolve_vehicle_path(
    req: &SessionRequest<'_>,
    catalogue: Option<&GameCatalogue>,
    service: Option<&CatalogueService>,
    (install, root): (&OmsiInstall, &Path),
) -> Option<PathBuf> {
    match req.vehicle_path {
        Some(p) => Some(p.to_path_buf()),
        None if req.no_vehicle => None,
        None => {
            let id = catalogue
                .and_then(|c| {
                    c.vehicles.iter().find(|v| {
                        v.id == req.selected_vehicle || v.full_name == req.selected_vehicle
                    })
                })
                .map(|v| v.id.as_str());
            id.and_then(|id| {
                service
                    .and_then(|s| s.catalogue.vehicle_marker(id).ok().flatten())
                    .map(|rel| root.join(rel))
                    .or_else(|| find_bus_file(install, id))
            })
        }
    }
}

/// Resolves map folder, installation root and vehicle for the session.
///
/// CLI paths win; otherwise the menu selection is mapped through the catalogue: a map's
/// catalogue id is its folder under `<OMSI>/maps`, a vehicle's id is its `.bus` file stem.
pub fn resolve_session_config(
    req: SessionRequest<'_>,
    catalogue: Option<&GameCatalogue>,
    service: Option<&CatalogueService>,
) -> Result<OmsiSessionConfig, String> {
    let root = req
        .omsi_path
        .map(Path::to_path_buf)
        .or_else(|| req.map_path.and_then(OmsiInstall::root_from_map_dir))
        .or_else(|| service.map(|s| s.root.clone()))
        .or_else(|| locate_omsi_root(None))
        .ok_or("OMSI installation not found: pass --omsi-path or set $OMSI_PATH")?;
    let mut install = OmsiInstall::new(&root);
    if let Some(s) = service {
        install = install
            .with_lookup(s.path_lookup())
            .with_name_lookup(s.name_lookup())
            .with_twin_lookup(s.twin_lookup())
            .with_relocate_lookup(s.relocate_lookup());
    }

    let map_dir = resolve_map_dir(&req, catalogue, &install, &root)?;
    if !map_dir.is_dir() {
        return Err(format!("map folder does not exist: {}", map_dir.display()));
    }

    let vehicle_path = resolve_vehicle_path(&req, catalogue, service, (&install, &root));
    if vehicle_path.is_none() && !req.no_vehicle {
        tracing::warn!(
            selected = req.selected_vehicle,
            "selected vehicle has no .bus file in the installation; falling back to the map's ailists.cfg"
        );
    }
    let human_path = pick_driver_human(&root, service);
    Ok(OmsiSessionConfig {
        root,
        map_dir,
        vehicle_path,
        entry_point: req.selected_entry_point.to_string(),
        start_station: None,
        livery: req.selected_livery.to_string(),
        setvars: Vec::new(),
        human_path,
        lookup: service.map(CatalogueService::path_lookup),
        name_lookup: service.map(CatalogueService::name_lookup),
        twin_lookup: service.map(CatalogueService::twin_lookup),
        relocate_lookup: service.map(CatalogueService::relocate_lookup),
    })
}

/// Chooses the player's character: a `.hum` whose name says *driver*, else the first one.
pub(in super::super) fn pick_driver_human(
    root: &Path,
    service: Option<&CatalogueService>,
) -> Option<PathBuf> {
    // The catalogue lists the profiles; without it (no catalogue, or it failed to open) the
    // install's `Humans` folder is walked instead, so the driver does not depend on it.
    let catalogued = service
        .and_then(|s| s.catalogue.human_markers().ok())
        .unwrap_or_default();
    let list = if catalogued.is_empty() {
        super::driver_human::installed_human_profiles(root)
    } else {
        catalogued
    };
    let rel = list
        .iter()
        .find(|p| p.to_lowercase().contains("driver"))
        .or_else(|| list.first())?;
    Some(root.join(rel))
}

/// Finds `<OMSI>/Vehicles/<any folder>/<id>.bus`.
pub(in super::super) fn find_bus_file(install: &OmsiInstall, id: &str) -> Option<PathBuf> {
    let vehicles = install.find_file("Vehicles")?;
    let file = format!("{id}.bus");
    std::fs::read_dir(vehicles)
        .ok()?
        .flatten()
        .filter(|e| e.path().is_dir())
        .find_map(|e| install.find_in(&e.path(), &file))
}
