//! the requests of the stop: who wants to board and who wants to get off.

use super::*;

impl PassengerSim {
    /// Entry doors somebody waits at (`PAX_Entry<n>_Req`).
    #[must_use]
    pub fn entry_requests(&self) -> Vec<bool> {
        let mut r = vec![false; self.entry_nodes.len()];
        for p in &self.passengers {
            if let Phase::WaitingOutside { entry } = p.phase {
                r[entry] = true;
            }
        }
        r
    }

    /// Exit doors somebody waits at (`PAX_Exit<n>_Req`).
    #[must_use]
    pub fn exit_requests(&self) -> Vec<bool> {
        let mut r = vec![false; self.exit_nodes.len()];
        for p in &self.passengers {
            if let Phase::WaitingToLeave { exit } = p.phase {
                r[exit] = true;
            }
        }
        r
    }

    /// Exit doors a rider wants for the next stop: the rider has one stop left to ride and gets off
    /// at the exit nearest their place. The scripts latch this into the stop request (`haltewunsch`).
    #[must_use]
    pub fn stop_requests(&self) -> Vec<bool> {
        let mut r = vec![false; self.exit_nodes.len()];
        for p in &self.passengers {
            if matches!(p.phase, Phase::Settled { .. }) && p.stops_left == 1 {
                if let Some(slot) = r.get_mut(self.nearest_exit(p.at)) {
                    *slot = true;
                }
            }
        }
        r
    }

    /// The bus reached a stop, not known in its run (a free drive, or a stop the run does not
    /// name): every rider counts the stop, and those whose ride is over head for the nearest exit.
    pub fn arrive_at_stop(&mut self) {
        self.arrive(None);
    }

    /// The bus reached stop `index` of its run of `len` stops. A rider who alights at a stop of the
    /// run gets off at that stop or at a later one; the others count the stop as
    /// [`arrive_at_stop`](Self::arrive_at_stop) does.
    pub fn arrive_at_run_stop(&mut self, index: usize, len: usize) {
        self.arrive(Some((index, len)));
    }

    /// The arrival at a stop: the riders' stops left, and the exit of those who are done.
    fn arrive(&mut self, run: Option<(usize, usize)>) {
        self.run = run;
        let here = run.map(|(index, _)| index);
        for i in 0..self.passengers.len() {
            if !is_riding(&self.passengers[i]) {
                continue;
            }
            let p = &mut self.passengers[i];
            p.stops_left = match (p.alight_at, here) {
                (Some(stop), Some(index)) => {
                    u32::try_from(stop.saturating_sub(index)).unwrap_or(u32::MAX)
                }
                _ => p.stops_left.saturating_sub(1),
            };
            if p.stops_left == 0 {
                self.send_to_exit(i);
            }
        }
    }

    /// Sends passenger `i` to the exit nearest their place.
    fn send_to_exit(&mut self, i: usize) {
        let from = self.passengers[i].at;
        let exit = self.nearest_exit(from);
        let target = self.exit_nodes.get(exit).copied().unwrap_or(from);
        let p = &mut self.passengers[i];
        p.place = None;
        p.next = Next::Exit;
        p.route.clear();
        p.phase = Phase::Walking { to: target };
    }
}

/// Whether a passenger is still riding: seated, walking to a place or buying, but not on the way
/// out.
fn is_riding(p: &Passenger) -> bool {
    matches!(
        p.phase,
        Phase::Settled { .. }
            | Phase::Walking { .. }
            | Phase::Buying { .. }
            | Phase::Stamping { .. }
    ) && p.next != Next::Exit
}
