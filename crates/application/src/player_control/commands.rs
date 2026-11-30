use bevy_ecs::prelude::Message;
use simulation::MovementIntent;

#[derive(Message, Debug, Clone, Copy)]
pub struct PlayerMovementRequested(pub MovementIntent);
