use std::f32::consts::PI;

use bevy::prelude::*;

use super::{
    super::test_support::{press_replay, test_app, tick},
    CubeSpinPlugin,
    view::CubeView,
};

const STEPS_IN_ONE_SECOND: usize = 50;
const POSE_TOLERANCE: f32 = 1e-5;

#[test]
fn displays_a_quarter_turn_after_one_second_and_resets_on_replay() {
    let mut app = test_app(CubeSpinPlugin);
    assert_eq!(cube_transform(&mut app), Transform::IDENTITY);

    tick(&mut app, STEPS_IN_ONE_SECOND);

    let pose = cube_transform(&mut app);
    assert!(
        pose.translation
            .abs_diff_eq(Vec3::X * (PI / 3.0), POSE_TOLERANCE)
    );
    assert!((pose.rotation * Vec3::X).abs_diff_eq(-Vec3::Y, POSE_TOLERANCE));

    press_replay(&mut app);
    assert_eq!(cube_transform(&mut app), Transform::IDENTITY);
    tick(&mut app, STEPS_IN_ONE_SECOND);
    assert_eq!(cube_transform(&mut app), pose);
}

fn cube_transform(app: &mut App) -> Transform {
    let world = app.world_mut();
    let mut query = world.query_filtered::<&Transform, (With<CubeView>, With<Mesh3d>)>();
    *query.single(world).unwrap()
}
