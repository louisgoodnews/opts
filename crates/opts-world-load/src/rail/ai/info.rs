//! The read-only view of an AI rail vehicle that the control protocol shows (`rail.trains`): the
//! lane and position of its head unit, its speed, the lanes still ahead on its route, and whether
//! it drives a timetable run.

use super::*;
use opts_sim::pedestrian::LaneId;

/// A snapshot of one AI rail vehicle.
#[derive(Debug, Clone, PartialEq)]
pub struct AiTrainInfo {
    /// The lane the head unit is on.
    pub lane: LaneId,
    /// Distance along the lane (m).
    pub s: f32,
    /// Direction of travel along the lane (`1` or `-1`).
    pub dir: i8,
    /// Speed (m/s).
    pub speed: f32,
    /// Whether it is a rider of the bike pool rather than a rail vehicle.
    pub bike: bool,
    /// Whether it drives a timetable run (it has a plan).
    pub scheduled: bool,
    /// The lanes still ahead on its route, in order.
    pub route: Vec<LaneId>,
}

impl AiTrain {
    /// The snapshot of this vehicle.
    #[must_use]
    pub fn info(&self) -> AiTrainInfo {
        info_of(self.bike, self.plan.is_some(), self.speed, &self.train)
    }
}

/// The snapshot built from the parts of an AI vehicle.
fn info_of(bike: bool, scheduled: bool, speed: f32, train: &Train) -> AiTrainInfo {
    AiTrainInfo {
        lane: train.lane,
        s: train.s,
        dir: train.dir,
        speed,
        bike,
        scheduled,
        route: train.route.iter().copied().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_snapshot_copies_position_speed_flags_and_the_route_ahead() {
        let mut train = Train::new(7, 12.5, -1);
        train.route = [8, 9].into_iter().collect();
        let info = info_of(false, true, 4.0, &train);
        assert_eq!(
            info,
            AiTrainInfo {
                lane: 7,
                s: 12.5,
                dir: -1,
                speed: 4.0,
                bike: false,
                scheduled: true,
                route: vec![8, 9],
            }
        );
    }

    #[test]
    fn an_unscheduled_rider_has_no_route_and_says_so() {
        let train = Train::new(3, 0.0, 1);
        let info = info_of(true, false, 0.0, &train);
        assert!(info.bike && !info.scheduled && info.route.is_empty());
    }
}
