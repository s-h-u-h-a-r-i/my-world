use std::f64::consts::{FRAC_PI_2, PI};

use glam::{DQuat, DVec3};
use simulation::physics::{
    Orientation, StepInterval,
    rigid_bodies::{AngularMotion, PrincipalInertia},
};

const AXIS_TOLERANCE: f64 = 1e-12;

#[test]
fn rotates_about_world_momentum_for_a_cube_with_no_applied_torque() {
    let inertia = PrincipalInertia::new(DVec3::splat(2.0)).unwrap();
    let initial_pose = Orientation::new(DQuat::from_rotation_z(FRAC_PI_2)).unwrap();
    let momentum = DVec3::X * PI;
    let initial = AngularMotion::new(inertia, initial_pose, momentum).unwrap();

    let next = initial
        .advance_torque_free(StepInterval::from_seconds(1.0).unwrap())
        .unwrap();

    // The initial pose maps local +X onto world +Y. With I = 2 kg·m² and
    // L = π kg·m²/s about world X, one second maps world +Y onto world +Z.
    let local_x_in_world = next.orientation().quaternion() * DVec3::X;
    assert!(local_x_in_world.abs_diff_eq(DVec3::Z, AXIS_TOLERANCE));
    assert_eq!(
        next.angular_momentum_kg_metres_squared_per_second(),
        momentum
    );
}

#[test]
fn zero_interval_and_zero_momentum_leave_orientation_unchanged() {
    let inertia = PrincipalInertia::new(DVec3::new(2.0, 3.0, 4.0)).unwrap();
    let pose = Orientation::new(DQuat::from_rotation_z(FRAC_PI_2)).unwrap();
    let moving = AngularMotion::new(inertia, pose, DVec3::X).unwrap();
    let still = AngularMotion::new(inertia, pose, DVec3::ZERO).unwrap();

    assert_eq!(
        moving
            .advance_torque_free(StepInterval::from_seconds(0.0).unwrap())
            .unwrap(),
        moving
    );
    assert_eq!(
        still
            .advance_torque_free(StepInterval::from_seconds(1.0).unwrap())
            .unwrap(),
        still
    );
}

#[test]
fn follows_the_torque_free_motion_of_a_symmetric_top() {
    let inertia = PrincipalInertia::new(DVec3::new(2.0, 2.0, 3.0)).unwrap();
    let momentum = DVec3::new(1.0, 0.0, 1.0);
    let mut spin = AngularMotion::new(inertia, Orientation::IDENTITY, momentum).unwrap();
    let step = StepInterval::from_seconds(0.001).unwrap();
    let steps = 500;
    let duration_seconds = step.as_seconds() * f64::from(steps);
    for _ in 0..steps {
        spin = spin.advance_torque_free(step).unwrap();
    }

    // The symmetric top precesses around L at |L| / I_perpendicular.
    // Its body-frame rotation is (1 / I_parallel - 1 / I_perpendicular) * L_z.
    let precession = DQuat::from_axis_angle(
        momentum.normalize(),
        momentum.length() * duration_seconds / 2.0,
    );
    let local_spin = DQuat::from_rotation_z((1.0 / 3.0 - 1.0 / 2.0) * duration_seconds);
    let expected = precession * local_spin;
    let actual = spin.orientation().quaternion();
    let numerical_tolerance = 1e-7;
    for axis in [DVec3::X, DVec3::Y, DVec3::Z] {
        assert!((actual * axis).abs_diff_eq(expected * axis, numerical_tolerance));
    }
    assert_eq!(
        spin.angular_momentum_kg_metres_squared_per_second(),
        momentum
    );
}
