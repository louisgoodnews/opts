//! boarding: passengers taking a place, and where the people inside are counted.

use super::*;

impl PassengerSim {
    /// A passenger of `age` who rides `stops` stops arrives at entry `entry` (clamped to the
    /// entries there are). `None` when the unit has no entry.
    pub fn board(&mut self, age: u32, stops: u32, entry: usize) -> Option<u32> {
        self.board_to(age, stops, entry, None)
    }

    /// Like [`board`](Self::board), for a passenger who wants to go to `dest`.
    pub fn board_to(
        &mut self,
        age: u32,
        stops: u32,
        entry: usize,
        dest: Option<Destination>,
    ) -> Option<u32> {
        if self.entry_nodes.is_empty() {
            return None;
        }
        let entry = entry.min(self.entry_nodes.len() - 1);
        let node = self.entry_nodes[entry];
        let id = self.next_id;
        self.next_id += 1;
        self.passengers.push(Passenger {
            id,
            age,
            phase: Phase::WaitingOutside { entry },
            ticket: None,
            stamped: false,
            stops_left: stops.max(1),
            alight_at: None,
            position: self.graph.points.get(node).copied().unwrap_or(Vec3::ZERO),
            unit: self.graph.unit(node),
            at: node,
            route: Vec::new(),
            next: Next::Place,
            place: None,
            dest,
        });
        Some(id)
    }

    /// Where the bus is in its run: the index of the stop it last reached and the stops of the run
    /// (`None` without a run, or after an arrival the run does not name).
    #[must_use]
    pub fn run(&self) -> Option<(usize, usize)> {
        self.run
    }

    /// Makes passenger `id` get off at stop `stop` of the bus's run: their stops to ride become the
    /// stops from the bus's current stop to `stop`. Nothing happens for an unknown passenger.
    pub fn set_alight(&mut self, id: u32, stop: usize) {
        let here = self.run.map_or(0, |(index, _)| index);
        if let Some(p) = self.passengers.iter_mut().find(|p| p.id == id) {
            p.alight_at = Some(stop);
            p.stops_left = u32::try_from(stop.saturating_sub(here)).unwrap_or(u32::MAX);
        }
    }

    /// Passengers inside the unit (not waiting outside).
    #[must_use]
    pub fn humans_inside(&self) -> usize {
        self.passengers
            .iter()
            .filter(|p| !matches!(p.phase, Phase::WaitingOutside { .. }))
            .count()
    }

    /// Passengers inside each of `units` units of the chain, head first (M-0124): the people
    /// aboard counted by the unit they are in; a unit beyond the list holds nobody.
    #[must_use]
    pub fn humans_inside_by_unit(&self, units: usize) -> Vec<usize> {
        let mut counts = vec![0; units];
        for p in &self.passengers {
            if !matches!(p.phase, Phase::WaitingOutside { .. }) {
                if let Some(c) = counts.get_mut(p.unit) {
                    *c += 1;
                }
            }
        }
        counts
    }

    /// Passengers on place `place` (`GetHumanCountOnSeat`).
    #[must_use]
    pub fn on_place(&self, place: usize) -> usize {
        self.passengers
            .iter()
            .filter(|p| p.phase == Phase::Settled { place })
            .count()
    }

    /// Passengers walking along link `link` (`GetHumanCountOnPathLink`).
    #[must_use]
    pub fn on_link(&self, link: usize) -> usize {
        self.passengers
            .iter()
            .filter(|p| {
                matches!(p.phase, Phase::Walking { .. })
                    && p.route
                        .first()
                        .is_some_and(|&to| self.graph.link_between(p.at, to) == Some(link))
            })
            .count()
    }
}
