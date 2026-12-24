//! Headless test helpers: a [`TestAppBuilder`] that builds an [`App`] whose `FixedUpdate`
//! advances on a manual clock, and the [`StepFixedTicks`] extension that steps it.
//!
//! The builder sets the manual clock step and `Time<Fixed>` to the same tick, so one
//! [`App::update`] runs exactly one `FixedUpdate`. No window and no renderer are involved.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::{Fixed, TimeUpdateStrategy};

/// Default fixed tick of the test clock: 60 Hz, the rate the vehicle tests use.
pub const DEFAULT_TICK: Duration = Duration::from_nanos(1_000_000_000 / 60);

/// Builds a headless [`App`] for tests of `FixedUpdate` systems.
#[derive(Debug, Clone, Copy)]
pub struct TestAppBuilder {
    tick: Duration,
}

impl Default for TestAppBuilder {
    fn default() -> Self {
        Self { tick: DEFAULT_TICK }
    }
}

impl TestAppBuilder {
    /// A builder with the [`DEFAULT_TICK`] (60 Hz).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the fixed tick, which is also the manual clock step.
    #[must_use]
    pub fn with_tick(mut self, tick: Duration) -> Self {
        self.tick = tick;
        self
    }

    /// Builds the app: [`MinimalPlugins`], a manual clock that advances by one tick per update,
    /// and `Time<Fixed>` set to the same tick.
    #[must_use]
    pub fn build(self) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(self.tick))
            .insert_resource(Time::<Fixed>::from_duration(self.tick));
        app
    }
}

/// Steps an [`App`] through fixed ticks.
pub trait StepFixedTicks {
    /// Updates the app until `n` more `FixedUpdate` runs have happened.
    ///
    /// The count is taken from `Time<Fixed>`, not from the number of updates: Bevy's first
    /// update advances no virtual time, so it runs no tick.
    fn step_fixed_ticks(&mut self, n: u32);
}

impl StepFixedTicks for App {
    fn step_fixed_ticks(&mut self, n: u32) {
        let target = {
            let fixed = self.world().resource::<Time<Fixed>>();
            let step = fixed.timestep();
            assert!(
                !step.is_zero(),
                "TestAppBuilder fixed tick must be non-zero"
            );
            fixed.elapsed() + step * n
        };
        while self.world().resource::<Time<Fixed>>().elapsed() < target {
            self.update();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts the `FixedUpdate` runs in the test app.
    #[derive(Resource, Default)]
    struct Ticks(u32);

    fn count_tick(mut ticks: ResMut<Ticks>) {
        ticks.0 += 1;
    }

    #[test]
    fn test_app_builder_runs_one_fixed_tick_per_update() {
        let mut app = TestAppBuilder::new().build();
        app.init_resource::<Ticks>()
            .add_systems(FixedUpdate, count_tick);
        app.step_fixed_ticks(10);
        assert_eq!(app.world().resource::<Ticks>().0, 10);
    }
}
