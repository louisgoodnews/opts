//! Gap and conflict queries: leader, signals, conflict zones.

use super::*;

impl TrafficWorld {
    /// The lanes ahead of agent `i` with the distance from its front bumper to each lane's start
    /// (negative for the current lane), up to [`LOOKAHEAD_M`].
    pub(crate) fn lookahead(&self, i: usize) -> Vec<(LaneId, f64)> {
        let a = &self.agents[i];
        let mut out = vec![(a.lane, -a.s)];
        let Some(lane) = self.graph.lane(a.lane) else {
            return out;
        };
        let mut offset = lane.length() - a.s;
        for p in &a.plan {
            if offset > LOOKAHEAD_M {
                break;
            }
            out.push((*p, offset));
            offset += self.graph.lane(*p).map_or(0.0, |l| l.length());
        }
        out
    }

    /// The nearest vehicle ahead of agent `i` along its lookahead: `(net gap, its speed)`.
    pub(crate) fn leader(
        &self,
        i: usize,
        look: &[(LaneId, f64)],
        by_lane: &HashMap<LaneId, Vec<usize>>,
    ) -> Option<(f64, f64)> {
        let a = &self.agents[i];
        for &(lane, off) in look {
            let Some(list) = by_lane.get(&lane) else {
                continue;
            };
            let o = if lane == a.lane {
                // Lists are sorted by (s, id) in `agents_by_lane`, so the search is logarithmic.
                let pos = list
                    .binary_search_by(|&j| {
                        let o = &self.agents[j];
                        o.s.total_cmp(&a.s).then(o.id.cmp(&a.id))
                    })
                    .ok()?;
                list.get(pos + 1)
            } else {
                list.first()
            };
            if let Some(&j) = o {
                let o = &self.agents[j];
                return Some((off + o.s - o.params.length, o.speed));
            }
        }
        None
    }

    /// The gap (m) to the start of the lane whose light agent `i` has to stop for, if any:
    /// red and red + yellow stop it, yellow only when it can stop at a comfortable deceleration.
    pub(super) fn signal_gap(&self, i: usize, look: &[(LaneId, f64)]) -> Option<f64> {
        let a = &self.agents[i];
        for &(lane_id, off) in look {
            if off < 0.5 {
                continue;
            }
            let Some(key) = self.graph.lane(lane_id).and_then(|l| l.signal) else {
                continue;
            };
            let Some(program) = self.signals.get(&key) else {
                continue;
            };
            let reach = if program.approach > 0.0 {
                program.approach
            } else {
                DEFAULT_APPROACH_M
            };
            if off > reach.max(DEFAULT_APPROACH_M) {
                continue;
            }
            let stop = match program.aspect_at(self.clock()) {
                Aspect::Stop => true,
                Aspect::Yellow => {
                    off > a.speed * a.speed / (2.0 * a.params.yellow_decel(YELLOW_COMFORT_DECEL))
                }
                Aspect::Go | Aspect::Off => false,
            };
            if stop {
                return Some((off - SIGNAL_STOP_MARGIN_M).max(0.0));
            }
        }
        None
    }

    /// Refills `by_lane` with the agents per lane, rearmost first; ties broken by id so the order is
    /// deterministic. Lists keep their capacity; lanes without agents are removed, as if the map
    /// were built from scratch.
    pub(crate) fn refill_agents_by_lane(&self, by_lane: &mut HashMap<LaneId, Vec<usize>>) {
        for list in by_lane.values_mut() {
            list.clear();
        }
        for (i, a) in self.agents.iter().enumerate() {
            by_lane.entry(a.lane).or_default().push(i);
        }
        by_lane.retain(|_, list| !list.is_empty());
        for list in by_lane.values_mut() {
            list.sort_by(|&x, &y| {
                let (a, b) = (&self.agents[x], &self.agents[y]);
                a.s.total_cmp(&b.s).then(a.id.cmp(&b.id))
            });
        }
    }
}
