use bevy_ecs::prelude::Message;
use simulation::{LookIntent, MovementIntent};

#[derive(Message, Debug, Clone, Copy)]
pub struct PlayerMovementRequested(pub MovementIntent);

#[derive(Message, Debug, Clone, Copy)]
pub struct PlayerLookRequested(pub LookIntent);
