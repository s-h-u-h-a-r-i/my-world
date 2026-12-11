use bevy::prelude::*;

use super::super::test_support::{press_replay, test_app, tick, visible_positions};
use super::SphereCubeCollisionPlugin;

const POSITION_TOLERANCE_METRES: f32 = 1e-5;
const TWO_SECONDS_OF_FIXED_TICKS: usize = 100;

#[test]
fn displays_the_centred_collision_and_replays_it() {
    let mut app = test_app(SphereCubeCollisionPlugin);

    check_positions(&mut app, -3.75, 0.0);
    tick(&mut app, TWO_SECONDS_OF_FIXED_TICKS);
    // The sphere reaches the cube at one second, then the cube travels 2 m.
    check_positions(&mut app, -1.75, 2.0);

    press_replay(&mut app);
    check_positions(&mut app, -3.75, 0.0);
}

fn check_positions(app: &mut App, sphere_x_metres: f32, cube_x_metres: f32) {
    let [sphere, cube] = visible_positions(app);
    assert!(sphere.abs_diff_eq(Vec3::X * sphere_x_metres, POSITION_TOLERANCE_METRES));
    assert!(cube.abs_diff_eq(Vec3::X * cube_x_metres, POSITION_TOLERANCE_METRES));
}
