use std::f64::consts::{PI, TAU};

use bevy_ecs::prelude::*;
use bevy_time::{Fixed, Time};

use super::{BodyFacing, BodyTurning, LookIntent};

pub(super) fn turn_toward_look(
    time: Res<Time<Fixed>>,
    mut characters: Query<(&mut BodyFacing, &LookIntent, &BodyTurning)>,
) {
    for (mut facing, intent, turning) in &mut characters {
        let Some(target) = intent.yaw_radians() else {
            continue;
        };

        let difference = (target - facing.yaw_radians() + PI).rem_euclid(TAU) - PI;
        let excess = difference.abs() - turning.comfortable_angle_radians;

        if excess <= 0.0 {
            continue;
        }

        let maximum_step = turning.turn_rate_radians_per_second * time.delta_secs_f64();
        let step = excess.min(maximum_step) * difference.signum();

        *facing = BodyFacing::from_yaw_radians(facing.yaw_radians() + step);
    }
}
