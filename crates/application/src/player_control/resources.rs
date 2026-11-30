use bevy_ecs::prelude::{Entity, Resource};

#[derive(Resource, Debug, Clone, Copy)]
pub struct PlayedCharacter(pub Entity);
