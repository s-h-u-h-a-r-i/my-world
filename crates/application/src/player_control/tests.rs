use super::{PlayedCharacter, PlayerMovementRequested};
use crate::ApplicationPlugin;
use bevy_app::App;
use simulation::{DVec3, MovementIntent};

#[test]
fn requests_update_only_the_played_character_and_release_clears_its_intention() {
    let mut app = App::new();
    app.add_plugins(ApplicationPlugin);

    let played = app.world_mut().spawn(MovementIntent::default()).id();
    let other = app.world_mut().spawn(MovementIntent::default()).id();

    app.insert_resource(PlayedCharacter(played));
    app.world_mut()
        .write_message(PlayerMovementRequested(MovementIntent::new(DVec3::X)));
    app.update();

    assert_eq!(
        app.world()
            .get::<MovementIntent>(played)
            .unwrap()
            .direction(),
        DVec3::X
    );
    assert_eq!(
        *app.world().get::<MovementIntent>(other).unwrap(),
        MovementIntent::default()
    );

    app.world_mut()
        .write_message(PlayerMovementRequested(MovementIntent::default()));
    app.update();

    assert_eq!(
        *app.world().get::<MovementIntent>(played).unwrap(),
        MovementIntent::default()
    );
}

#[test]
fn latest_request_in_a_frame_wins() {
    let mut app = App::new();
    app.add_plugins(ApplicationPlugin);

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
    let mut app = App::new();
    app.add_plugins(ApplicationPlugin);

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
