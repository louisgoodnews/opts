//! The lane network of the resident tiles and the agents on it: the state the traffic systems share.

use std::sync::atomic::{AtomicU64, Ordering};

use super::*;
use opts_bevy::bevy::ecs::component::{
    Component, ComponentCloneBehavior, ComponentId, Mutable, RequiredComponentsRegistrator,
    StorageType,
};
use opts_bevy::bevy::ecs::resource::Resource;
use opts_bevy::resource_marker;
use opts_traffic::{EventLog, EventLogConfig};

/// The lane network of the resident tiles and the agents on it.
pub struct TrafficState {
    pub(super) world: TrafficWorld,
    /// Road lane segments per resident tile.
    pub(super) segments: HashMap<(i32, i32), Vec<LaneSegment>>,
    /// Light programs of the junction objects per resident tile.
    pub(super) signals: HashMap<(i32, i32), Vec<(SignalKey, SignalProgram)>>,
    /// The segments changed; the graph is rebuilt before the next step.
    pub(super) dirty: bool,
    pub(super) road_length_m: f64,
    /// Footprints of the parked vehicles of each resident tile: the traffic stops behind them or
    /// drives round them like round the player's vehicle.
    pub(super) parked: HashMap<(i32, i32), Vec<opts_traffic::Obstacle>>,
}

impl Component for TrafficState {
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

impl Resource for TrafficState {}

/// Seed of the traffic world's random choices.
const TRAFFIC_SEED: u64 = 0x7AF1_C001;

/// A `world_id` for the event log that no other traffic state of this process has.
fn next_world_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl TrafficState {
    /// Forgets the lanes and vehicles for a new session. The traffic world stays the same
    /// publisher: its event log goes on with the next session id and a new epoch, so a reader
    /// keeps its place, is told of the epoch, and no identity repeats.
    pub(super) fn start_session(&mut self) {
        let session_id = self.world.event_log().session_id() + 1;
        let mut world = std::mem::take(self).world;
        world.reset(LaneGraph::default(), TRAFFIC_SEED, session_id);
        self.world = world;
    }

    /// The canonical facts of the road traffic (ADR-0062), read-only. A system keeps its own
    /// [`opts_traffic::EventReader`] and reads at any time; a headless run reads the same log
    /// from its [`TrafficWorld`].
    #[must_use]
    pub fn event_log(&self) -> &EventLog {
        self.world.event_log()
    }

    /// The parked vehicles within `radius` metres of `centre` (session frame).
    pub(crate) fn parked_near(
        &self,
        centre: DVec2,
        radius: f64,
    ) -> impl Iterator<Item = opts_traffic::Obstacle> + '_ {
        self.parked
            .values()
            .flatten()
            .filter(move |o| o.centre.distance(centre) <= radius)
            .copied()
    }

    /// Behaviour counters of the traffic world (hard brakes, aborted lane changes).
    #[must_use]
    pub fn stats(&self) -> opts_traffic::TrafficStats {
        self.world.stats()
    }

    /// Vehicles on the lanes (scheduled ones included).
    #[must_use]
    pub fn agent_count(&self) -> usize {
        self.world.agents().len()
    }

    /// World position and compass heading of the vehicles `keep` accepts (the maps draw the
    /// scheduled ones).
    pub fn poses_where(&self, keep: impl Fn(AgentId) -> bool, out: &mut Vec<(DVec2, f32)>) {
        let graph = self.world.graph();
        out.extend(
            self.world
                .agents()
                .iter()
                .filter(|a| keep(a.id))
                .filter_map(|a| a.pose(graph))
                .map(|(p, h)| (p, h as f32)),
        );
    }

    /// The id, world position and heading of every vehicle on the lanes (what
    /// [`ScheduledTraffic::buses`](super::ScheduledTraffic::buses) takes).
    #[must_use]
    pub fn agent_poses(&self) -> Vec<(AgentId, [f64; 2], f64)> {
        let graph = self.world.graph();
        self.world
            .agents()
            .iter()
            .filter_map(|a| a.pose(graph).map(|(p, h)| (a.id, p.to_array(), h)))
            .collect()
    }

    /// Sets the obstacles of the next steps: `obstacles` and the parked vehicles within 400 m of
    /// the camera (the traffic lives within 320 m of it).
    pub(crate) fn set_obstacles_with_parked(
        &mut self,
        mut obstacles: Vec<opts_traffic::Obstacle>,
        camera: Option<&GlobalTransform>,
    ) {
        if let Some(cam) = camera {
            let centre = DVec2::new(
                f64::from(cam.translation().x),
                -f64::from(cam.translation().z),
            );
            obstacles.extend(self.parked_near(centre, 400.0));
        }
        self.world.set_obstacles(obstacles);
    }

    /// The agents on the lanes (scheduled ones included), in id order.
    #[must_use]
    pub fn agents(&self) -> &[opts_traffic::Agent] {
        self.world.agents()
    }

    /// The lane graph of the resident tiles.
    #[must_use]
    pub fn lane_graph(&self) -> &LaneGraph {
        self.world.graph()
    }

    /// Whether the lanes of tile `key` are in the graph (the tile is resident).
    #[must_use]
    pub fn has_tile(&self, key: (i32, i32)) -> bool {
        self.segments.contains_key(&key)
    }

    /// The aspect of the traffic light `key` at the session's clock; `None` when its program is
    /// not loaded.
    #[must_use]
    pub fn aspect(&self, key: opts_traffic::SignalKey) -> Option<opts_traffic::Aspect> {
        self.world.aspect(key)
    }
}

impl Default for TrafficState {
    /// No lanes and no vehicles, before the first session: session 0 of a new traffic world.
    fn default() -> Self {
        let log = EventLogConfig::new(0, next_world_id()).unwrap_or_default();
        Self {
            world: TrafficWorld::with_event_log(LaneGraph::default(), TRAFFIC_SEED, log),
            segments: HashMap::new(),
            signals: HashMap::new(),
            dirty: false,
            road_length_m: 0.0,
            parked: HashMap::new(),
        }
    }
}

/// The mini map reads the road paths of the resident tiles (read-only, no copy of the lane graph).
impl crate::map_source::MapSource for TrafficState {
    fn roads_near(&self, centre: DVec2, radius_m: f64, out: &mut Vec<crate::map_source::MapRoad>) {
        for segment in self.segments.values().flatten() {
            if crate::map_source::may_touch(&segment.geometry, centre, radius_m) {
                out.push(crate::map_source::MapRoad {
                    geometry: segment.geometry,
                    width: segment.width,
                    on_course: false,
                    ahead: false,
                });
            }
        }
    }
}
