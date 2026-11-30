use bevy_app::App;
use bevy_time::{TimePlugin, TimeUpdateStrategy};
use simulation::{DVec3, MovementIntent, MovementSpeed, SimulationPlugin, WorldPosition};

use super::{PlayedCharacter, PlayerMovementRequested};
use crate::ApplicationPlugin;

const TOLERANCE_METRES: f64 = 0.000001;

fn application() -> App {
    let mut app = App::new();

    app.add_plugins((TimePlugin, SimulationPlugin, ApplicationPlugin))
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(0));

    app.update();

    app
}

fn advance_one_second(app: &mut App) {
    app.insert_resource(TimeUpdateStrategy::FixedTimesteps(1));

    for _ in 0..60 {
        app.update();
    }
}

#[test]
fn requests_move_only_the_played_character_and_a_stop_request_stops_it() {
    let mut app = application();

    let played = app
        .world_mut()
        .spawn((
            WorldPosition::new(DVec3::ZERO),
            MovementIntent::default(),
            MovementSpeed::new(2.0),
        ))
        .id();

    let other = app
        .world_mut()
        .spawn((
            WorldPosition::new(DVec3::ZERO),
            MovementIntent::default(),
            MovementSpeed::new(2.0),
        ))
        .id();

    app.insert_resource(PlayedCharacter(played));

    app.world_mut()
        .write_message(PlayerMovementRequested(MovementIntent::new(DVec3::X)));

    advance_one_second(&mut app);

    let moved_to = app
        .world()
        .get::<WorldPosition>(played)
        .unwrap()
        .coordinates();

    assert!(moved_to.distance(DVec3::X * 2.0) < TOLERANCE_METRES);
    assert_eq!(
        app.world()
            .get::<WorldPosition>(other)
            .unwrap()
            .coordinates(),
        DVec3::ZERO
    );

    app.world_mut()
        .write_message(PlayerMovementRequested(MovementIntent::default()));

    advance_one_second(&mut app);

    assert_eq!(
        app.world()
            .get::<WorldPosition>(played)
            .unwrap()
            .coordinates(),
        moved_to
    );
}

#[test]
fn latest_request_in_a_frame_wins() {
    let mut app = application();

    let character = app.world_mut().spawn(MovementIntent::default()).id();

    app.insert_resource(PlayedCharacter(character));

    for direction in [DVec3::X, DVec3::NEG_Z] {
        app.world_mut()
            .write_message(PlayerMovementRequested(MovementIntent::new(direction)));
    }

    app.update();

    assert_eq!(
        app.world()
            .get::<MovementIntent>(character)
            .unwrap()
            .direction(),
        DVec3::NEG_Z
    );
}

#[test]
fn request_without_a_played_character_is_discarded_not_replayed() {
    let mut app = application();

    app.world_mut()
        .write_message(PlayerMovementRequested(MovementIntent::new(DVec3::X)));

    app.update();

    let character = app.world_mut().spawn(MovementIntent::default()).id();

    app.insert_resource(PlayedCharacter(character));
    app.update();

    assert_eq!(
        *app.world().get::<MovementIntent>(character).unwrap(),
        MovementIntent::default()
    );
}
