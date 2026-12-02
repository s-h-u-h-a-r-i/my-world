use bevy_ecs::prelude::Component;

use super::facing::{BodyFacing, BodyTurning, LookIntent};

#[derive(Component, Debug)]
#[require(BodyFacing, BodyTurning, LookIntent)]
pub struct Character;
