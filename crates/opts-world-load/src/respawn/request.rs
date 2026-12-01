//! The vehicle requests of a running session: the request, its context and the handler.

use super::*;
use crate::load_job::LoadAssetsParams;
use opts_bevy::bevy::ecs::component::{
    Component, ComponentCloneBehavior, ComponentId, Mutable, RequiredComponentsRegistrator,
    StorageType,
};
use opts_bevy::bevy::ecs::resource::Resource;
use opts_bevy::resource_marker;

/// The spawn request being worked on: it is built on the next frame. One at a time; the others
/// wait in the registry as [`Lifecycle::Spawning`] records.
///
/// [`Lifecycle::Spawning`]: opts_game_state::session_vehicles::Lifecycle::Spawning
pub struct SpawnVehicleRequest {
    /// The registry id of the vehicle being built.
    pub id: VehicleId,
    pub(super) entry: (u32, String),
    pub(super) point: SpawnPoint,
}

impl Component for SpawnVehicleRequest {
    const STORAGE_TYPE: StorageType = StorageType::SparseSet;
    type Mutability = Mutable;

    fn register_required_components(
        _component_id: ComponentId,
        required_components: &mut RequiredComponentsRegistrator,
    ) {
        resource_marker::register_resource_marker::<Self>(required_components);
    }

    fn clone_behavior() -> ComponentCloneBehavior {
        ComponentCloneBehavior::Default
    }
}

impl Resource for SpawnVehicleRequest {}

/// Traffic and session vehicles (what makes a bus stop occupied).
pub(super) type VehicleFilter = Or<(
    With<super::super::traffic::TrafficVehicle>,
    With<opts_bevy::VehicleController>,
)>;

/// What the spawn-request system reads and writes besides the world-load state.
pub type RequestContext<'w, 's> = (
    ResMut<'w, SessionVehicles>,
    Option<Res<'w, SpawnVehicleRequest>>,
    Res<'w, EntryIndex>,
    ResMut<'w, CameraState>,
    Option<Res<'w, Localization>>,
    Query<'w, 's, &'static GlobalTransform, VehicleFilter>,
);

/// Works down the spawn requests of the registry: places the vehicle at its entry point, builds it
/// and makes it the active vehicle.
pub fn handle_vehicle_requests(
    mut commands: Commands,
    job: Option<ResMut<WorldLoadJob>>,
    mut stats: ResMut<WorldStats>,
    assets: LoadAssetsParams,
    ctx: RequestContext,
) {
    let mut assets = LoadAssets::from(assets);
    let (mut registry, flight, entries, mut camera, loc, vehicles) = ctx;
    let Some(mut job) = job else {
        return;
    };
    let in_flight = flight.as_ref().map(|f| f.id);
    if let Some(flight) = flight {
        // Cancelled (despawned before it existed): drop the request.
        let wanted = registry
            .get(flight.id)
            .is_some_and(|r| r.lifecycle == opts_game_state::session_vehicles::Lifecycle::Spawning);
        if !wanted {
            commands.remove_resource::<SpawnVehicleRequest>();
            return;
        }
        complete_flight(
            (&mut job, &mut stats, &mut commands),
            &mut assets,
            (&mut registry, &mut camera),
            (loc.as_deref(), &flight),
        );
        commands.remove_resource::<SpawnVehicleRequest>();
        return;
    }
    let Some(id) = registry.next_pending(in_flight) else {
        return;
    };
    let Some(rec) = registry.get(id).cloned() else {
        return;
    };
    let mut bus_path = PathBuf::from(&rec.bus_file);
    // A train formation: its first car is the vehicle, the others are coupled behind it by the loader.
    let formation_cars = match &rec.formation {
        Some(formation) => match crate::formation::resolve(formation, &job) {
            Ok(resolved) => {
                bus_path = resolved.head;
                resolved.cars
            }
            Err(issues) => {
                let text = join_issues(&issues);
                tracing::error!(at = %opts_bevy::position_tag(), formation = %formation.name, "formation cannot be spawned: {text}");
                registry.mark_failed(id, text);
                return;
            }
        },
        None => Vec::new(),
    };
    if !bus_path.is_file() {
        registry.mark_failed(id, format!("{}: no such vehicle file", rec.bus_file));
        tracing::error!(at = %opts_bevy::position_tag(), file = %rec.bus_file, "vehicle file not found; nothing spawned");
        return;
    }
    if let opts_game_state::session_vehicles::EntrySel::Stop(station) = rec.entry {
        place_at_stop(
            (&mut job, &mut commands, &mut registry),
            &vehicles,
            (id, &rec, bus_path, formation_cars),
            station,
        );
        return;
    }
    place_at_entry(
        (&mut job, &mut commands, &mut registry),
        &entries,
        (id, &rec, bus_path, formation_cars),
    );
}
