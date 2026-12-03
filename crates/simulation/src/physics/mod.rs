mod settings;
mod systems;

use avian3d::physics_transform::PhysicsTransformConfig;
use avian3d::prelude::*;
use bevy_app::{App, FixedUpdate, Plugin, PluginGroup, PreUpdate};
use bevy_ecs::schedule::IntoScheduleConfigs;
use bevy_math::Vec3;

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PhysicsTransformConfig {
            propagate_before_physics: false,
            transform_to_position: false,
            position_to_transform: false,
            transform_to_collider_scale: false,
        })
        .add_plugins(
            PhysicsPlugins::new(FixedUpdate)
                .build()
                .disable::<PhysicsInterpolationPlugin>(),
        )
        .insert_resource(Gravity(Vec3::new(
            0.0,
            -settings::GRAVITY_METRES_PER_SECOND_SQUARED,
            0.0,
        )))
        .add_systems(PreUpdate, systems::create_bodies)
        .add_systems(
            FixedUpdate,
            systems::apply_movement_forces.before(PhysicsSystems::Prepare),
        )
        .add_systems(
            FixedUpdate,
            systems::read_motion.after(PhysicsSystems::Writeback),
        );
    }
}
