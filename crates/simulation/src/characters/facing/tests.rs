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

fn facing_simulation(ticks_per_second: f64) -> bevy_app::App {
    use bevy_time::{Fixed, Time, TimePlugin, TimeUpdateStrategy};

    let mut app = bevy_app::App::new();

    app.add_plugins((TimePlugin, crate::SimulationPlugin))
        .insert_resource(Time::<Fixed>::from_hz(ticks_per_second))
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(0));

    app.update();
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));

    app
}

fn assert_heading(app: &bevy_app::App, entity: bevy_ecs::entity::Entity, degrees: f64) {
    let expected = BodyFacing::from_yaw_radians(degrees.to_radians()).forward();
    let actual = app.world().get::<BodyFacing>(entity).unwrap().forward();

    // Fixed tick durations are rounded to nanoseconds.
    assert!(
        actual.distance(expected) < 1e-7,
        "{actual:?} != {expected:?}"
    );
}

#[test]
fn absent_and_comfortable_look_intentions_do_not_turn_the_body() {
    use super::LookIntent;

    let mut app = facing_simulation(60.0);
    let idle = app.world_mut().spawn(Character).id();
    let mut comfortable = Vec::new();

    for degrees in [-60.0_f64, -30.0, 0.0, 30.0, 60.0] {
        comfortable.push(
            app.world_mut()
                .spawn((
                    Character,
                    LookIntent::from_yaw_radians(degrees.to_radians()),
                ))
                .id(),
        );
    }

    for _ in 0..60 {
        app.update();
    }

    for entity in comfortable.into_iter().chain([idle]) {
        assert_heading(&app, entity, 0.0);
    }
}

#[test]
fn turning_respects_elapsed_time_and_stops_at_the_comfortable_boundary() {
    use super::{BodyTurning, LookIntent};

    for ticks_per_second in [30.0, 60.0] {
        let mut app = facing_simulation(ticks_per_second);
        let character = app
            .world_mut()
            .spawn((
                Character,
                LookIntent::from_yaw_radians(170.0_f64.to_radians()),
                BodyTurning::new(60.0_f64.to_radians(), 90.0_f64.to_radians()),
            ))
            .id();

        for _ in 0..ticks_per_second as usize {
            app.update();
        }
        assert_heading(&app, character, 90.0);

        for _ in 0..ticks_per_second as usize {
            app.update();
        }
        assert_heading(&app, character, 110.0);

        for _ in 0..ticks_per_second as usize {
            app.update();
        }
        assert_heading(&app, character, 110.0);
    }
}

#[test]
fn turning_takes_the_short_path_across_zero_in_both_directions() {
    use super::LookIntent;

    let mut app = facing_simulation(60.0);
    let mut cases = Vec::new();

    for (start, target, expected) in [(350.0_f64, 70.0_f64, 10.0), (10.0, 290.0, 350.0)] {
        let entity = app
            .world_mut()
            .spawn((
                Character,
                BodyFacing::from_yaw_radians(start.to_radians()),
                LookIntent::from_yaw_radians(target.to_radians()),
            ))
            .id();

        cases.push((entity, expected));
    }

    for _ in 0..60 {
        app.update();
    }

    for (entity, expected) in cases {
        assert_heading(&app, entity, expected);
    }
}

#[test]
fn changing_or_clearing_the_intention_changes_the_next_tick() {
    use super::LookIntent;

    let mut app = facing_simulation(60.0);
    let character = app
        .world_mut()
        .spawn((
            Character,
            LookIntent::from_yaw_radians(120.0_f64.to_radians()),
        ))
        .id();

    app.update();
    assert_heading(&app, character, 3.0);

    *app.world_mut().get_mut::<LookIntent>(character).unwrap() =
        LookIntent::from_yaw_radians(-120.0_f64.to_radians());

    app.update();
    assert_heading(&app, character, 0.0);

    *app.world_mut().get_mut::<LookIntent>(character).unwrap() = LookIntent::default();

    app.update();
    assert_heading(&app, character, 0.0);
}

#[test]
fn invalid_intentions_and_turning_limits_are_rejected() {
    use super::{BodyTurning, LookIntent};

    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(std::panic::catch_unwind(|| LookIntent::from_yaw_radians(invalid)).is_err());
    }

    for (angle, rate) in [
        (-0.1, 1.0),
        (PI, 1.0),
        (f64::NAN, 1.0),
        (0.5, -1.0),
        (0.5, f64::INFINITY),
    ] {
        assert!(std::panic::catch_unwind(|| BodyTurning::new(angle, rate)).is_err());
    }
}
