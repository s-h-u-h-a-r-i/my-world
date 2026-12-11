mod app;
mod scenarios;

use scenarios::{
    sphere_collision::SphereCollisionPlugin, sphere_cube_collision::SphereCubeCollisionPlugin,
};

const SPHERE_CUBE_OPTION: &str = "--sphere-cube";

fn main() {
    if std::env::args().nth(1).as_deref() == Some(SPHERE_CUBE_OPTION) {
        app::run_scenario(SphereCubeCollisionPlugin::NAME, SphereCubeCollisionPlugin);
    } else {
        app::run_scenario(SphereCollisionPlugin::NAME, SphereCollisionPlugin);
    }
}
