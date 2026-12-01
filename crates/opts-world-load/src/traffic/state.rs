//! The lane network of the resident tiles and the agents on it: the state the traffic systems share.

use super::*;
use opts_bevy::bevy::ecs::component::{
    Component, ComponentCloneBehavior, ComponentId, Mutable, RequiredComponentsRegistrator,
    StorageType,
};
use opts_bevy::bevy::ecs::resource::Resource;
use opts_bevy::resource_marker;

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

impl TrafficState {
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
    fn default() -> Self {
        Self {
            world: TrafficWorld::new(LaneGraph::default(), 0x7AF1_C001),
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
