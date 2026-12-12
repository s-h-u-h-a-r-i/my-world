use bevy::prelude::*;

use super::super::{
    collision::CollisionPlayback,
    test_support::{press_replay, test_app, tick, visible_positions},
};
use super::SphereCollisionPlugin;

const STEPS_TO_IMPACT: usize = 100;
const STEPS_TO_FINISH: usize = 150;
const EXTRA_TICKS_AFTER_IMPACT: usize = 75;
const INITIAL_X_METRES: [f32; 2] = [-3.0, 3.0];
const FINAL_X_METRES: [f32; 2] = [-2.0, 2.0];

fn visible_x_positions(app: &mut App) -> [f32; 2] {
    visible_positions(app).map(|position| position.x)
}

#[test]
fn spawns_a_camera_and_two_spheres_at_the_initial_positions() {
    let mut app = test_app(SphereCollisionPlugin);
    assert_eq!(visible_x_positions(&mut app), INITIAL_X_METRES);
    let world = app.world_mut();
    assert_eq!(world.query::<&Camera3d>().iter(world).count(), 1);
}

#[test]
fn fixed_ticks_drive_the_visible_spheres_and_end_the_scenario() {
    let mut app = test_app(SphereCollisionPlugin);
    tick(&mut app, STEPS_TO_IMPACT);
    assert_eq!(visible_x_positions(&mut app), [-1.0, 1.0]);
    tick(&mut app, EXTRA_TICKS_AFTER_IMPACT);
    assert_eq!(visible_x_positions(&mut app), FINAL_X_METRES);
    assert!(app.world().resource::<CollisionPlayback>().is_complete());
}

#[test]
fn replay_key_restores_the_start_and_repeats_the_same_result() {
    let mut app = test_app(SphereCollisionPlugin);
    tick(&mut app, STEPS_TO_FINISH);
    let first_run = app
        .world()
        .resource::<CollisionPlayback>()
        .current()
        .bodies();

    press_replay(&mut app);

    assert_eq!(visible_x_positions(&mut app), INITIAL_X_METRES);
    assert!(!app.world().resource::<CollisionPlayback>().is_complete());
    tick(&mut app, STEPS_TO_FINISH);
    assert_eq!(
        app.world()
            .resource::<CollisionPlayback>()
            .current()
            .bodies(),
        first_run
    );
}
