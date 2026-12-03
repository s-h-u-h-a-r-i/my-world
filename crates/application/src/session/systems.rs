use bevy_ecs::prelude::*;
use simulation::{
    BodyFacing, Character, DVec3, Ground, MovementIntent, MovementSpeed, WorldPosition,
};

use super::settings::{
    GROUND_DEPTH_METRES, GROUND_THICKNESS_METRES, GROUND_WIDTH_METRES, STARTING_FACING_YAW_DEGREES,
    STARTING_MOVEMENT_SPEED_METRES_PER_SECOND, STARTING_POSITION_METRES,
};
use crate::PlayedCharacter;

pub(super) fn start_session(mut commands: Commands) {
    commands.spawn((
        Ground::new(
            GROUND_WIDTH_METRES,
            GROUND_DEPTH_METRES,
            GROUND_THICKNESS_METRES,
        ),
        WorldPosition::new(DVec3::ZERO),
    ));

    let character = commands
        .spawn((
            Character,
            WorldPosition::new(STARTING_POSITION_METRES),
            BodyFacing::from_yaw_radians(STARTING_FACING_YAW_DEGREES.to_radians()),
            MovementIntent::default(),
            MovementSpeed::new(STARTING_MOVEMENT_SPEED_METRES_PER_SECOND),
        ))
        .id();

    commands.insert_resource(PlayedCharacter(character));
}
