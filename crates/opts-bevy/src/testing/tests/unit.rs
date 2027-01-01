//! Unit tests of `opts-bevy/src/testing.rs`.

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
