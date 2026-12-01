mod settings;
mod systems;

#[cfg(test)]
mod tests;

use bevy_app::{App, Plugin, Startup};

pub struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, systems::start_session);
    }
}
