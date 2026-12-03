use crate::characters::movement_force;
use crate::{
    Character, CharacterBody, Ground, Motion, MovementIntent, MovementSpeed, WorldPosition,
};
use avian3d::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::{DVec3, Dir3, Quat};
use bevy_time::{Fixed, Time};
use bevy_transform::components::GlobalTransform;

pub(super) fn create_bodies(
    mut commands: Commands,
    characters: Query<
        (Entity, &WorldPosition, &CharacterBody),
        (With<Character>, Without<RigidBody>),
    >,
    grounds: Query<(Entity, &WorldPosition, &Ground), Without<RigidBody>>,
) {
    for (entity, position, body) in &characters {
        let capsule = Collider::capsule(
            body.radius_metres,
            body.height_metres - 2.0 * body.radius_metres,
        );
        let collider = Collider::compound(vec![(
            DVec3::Y * f64::from(body.height_metres / 2.0),
            Quat::IDENTITY,
            capsule,
        )]);

        commands.entity(entity).insert((
            RigidBody::Dynamic,
            Rotation::IDENTITY,
            GlobalTransform::IDENTITY,
            Position(position.coordinates()),
            collider,
            Mass(body.mass_kilograms),
            NoAutoMass,
            LockedAxes::ROTATION_LOCKED,
            Friction::new(super::settings::CONTACT_FRICTION_COEFFICIENT),
            Restitution::ZERO,
            ConstantForce::default(),
            SleepingDisabled,
        ));
    }

    for (entity, position, ground) in &grounds {
        commands.entity(entity).insert((
            RigidBody::Static,
            Rotation::IDENTITY,
            GlobalTransform::IDENTITY,
            Position(position.coordinates() - DVec3::Y * f64::from(ground.thickness_metres / 2.0)),
            Collider::cuboid(
                ground.width_metres,
                ground.thickness_metres,
                ground.depth_metres,
            ),
            Friction::new(super::settings::CONTACT_FRICTION_COEFFICIENT),
            Restitution::ZERO,
        ));
    }
}

pub(super) fn apply_movement_forces(
    time: Res<Time<Fixed>>,
    spatial: SpatialQuery,
    mut characters: Query<(
        Entity,
        &Position,
        &LinearVelocity,
        &CharacterBody,
        &MovementIntent,
        &MovementSpeed,
        &mut ConstantForce,
    )>,
) {
    for (entity, position, velocity, body, intent, speed, mut force) in &mut characters {
        let grounded = spatial
            .cast_ray(
                position.0 + DVec3::Y * f64::from(body.height_metres / 2.0),
                Dir3::NEG_Y,
                body.height_metres / 2.0 + super::settings::SUPPORT_PROBE_MARGIN_METRES,
                true,
                &SpatialQueryFilter::from_excluded_entities([entity]),
            )
            .is_some_and(|hit| hit.normal.y >= super::settings::MIN_SUPPORT_NORMAL_Y);

        force.0 = movement_force(
            *intent,
            *speed,
            velocity.0.as_dvec3(),
            f64::from(body.mass_kilograms),
            grounded,
            time.delta_secs_f64(),
        )
        .as_vec3();
    }
}

pub(super) fn read_motion(
    mut characters: Query<
        (&Position, &LinearVelocity, &mut WorldPosition, &mut Motion),
        With<Character>,
    >,
) {
    for (position, velocity, mut world_position, mut motion) in &mut characters {
        *world_position = WorldPosition::new(position.0);
        motion.velocity_metres_per_second = velocity.0.as_dvec3();
    }
}
