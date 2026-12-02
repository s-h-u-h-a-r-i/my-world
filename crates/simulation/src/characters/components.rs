use bevy_ecs::prelude::Component;

use super::facing::BodyFacing;

#[derive(Component, Debug)]
#[require(BodyFacing)]
pub struct Character;
