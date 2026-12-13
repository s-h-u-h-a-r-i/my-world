use bevy::prelude::*;

use crate::playback::REPLAY_SHORTCUT;

pub(super) fn test_app(install: fn(&mut App) -> Result<()>) -> App {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<ButtonInput<KeyCode>>();
    install(&mut app).unwrap();
    app.update();
    app
}

pub(super) fn tick(app: &mut App, count: usize) {
    let world = app.world_mut();
    for _ in 0..count {
        let mut time = world.resource_mut::<Time<Fixed>>();
        let interval = time.timestep();
        time.advance_by(interval);
        world.run_schedule(FixedUpdate);
    }
    app.update();
}

pub(super) fn press_replay(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(REPLAY_SHORTCUT.0);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
}
