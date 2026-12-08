mod app;
mod scenarios;

use scenarios::sphere_collision::SphereCollisionPlugin;

fn main() {
    app::run_scenario(SphereCollisionPlugin::NAME, SphereCollisionPlugin);
}
