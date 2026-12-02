use std::f64::consts::{FRAC_PI_2, PI, TAU};

use bevy_ecs::prelude::World;
use bevy_math::DVec3;

use super::BodyFacing;
use crate::Character;

#[test]
fn heading_matches_the_world_axis_convention() {
    for (yaw, expected) in [
        (0.0, DVec3::NEG_Z),
        (FRAC_PI_2, DVec3::NEG_X),
        (PI, DVec3::Z),
        (-FRAC_PI_2, DVec3::X),
    ] {
        let facing = BodyFacing::from_yaw_radians(yaw);
        assert!(facing.forward().distance(expected) < 1e-12);
    }
}

#[test]
fn equivalent_angles_have_the_same_heading() {
    for yaw in [FRAC_PI_2, FRAC_PI_2 + 3.0 * TAU, FRAC_PI_2 - 3.0 * TAU] {
        let facing = BodyFacing::from_yaw_radians(yaw);

        assert!((facing.yaw_radians() - FRAC_PI_2).abs() < 1e-12);
        assert!(facing.forward().distance(DVec3::NEG_X) < 1e-12);
    }
}

#[test]
fn characters_receive_a_default_facing_without_overriding_explicit_facing() {
    let mut world = World::new();

    let default_character = world.spawn(Character).id();
    let explicit_character = world
        .spawn((Character, BodyFacing::from_yaw_radians(FRAC_PI_2)))
        .id();

    assert_eq!(
        *world.get::<BodyFacing>(default_character).unwrap(),
        BodyFacing::default()
    );

    assert!(
        world
            .get::<BodyFacing>(explicit_character)
            .unwrap()
            .forward()
            .distance(DVec3::NEG_X)
            < 1e-12
    );
}

#[test]
fn non_finite_headings_are_rejected() {
    for yaw in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(std::panic::catch_unwind(|| BodyFacing::from_yaw_radians(yaw)).is_err());
    }
}
