mod app;
mod scenarios;

use std::{ffi::OsStr, process::ExitCode};

use scenarios::{
    cube_spin::CubeSpinPlugin, sphere_collision::SphereCollisionPlugin,
    sphere_cube_collision::SphereCubeCollisionPlugin,
};

const SPHERE_CUBE_OPTION: &str = "--sphere-cube";
const CUBE_SPIN_OPTION: &str = "--cube-spin";

#[derive(Debug, PartialEq, Eq)]
enum Scenario {
    Spheres,
    SphereCube,
    CubeSpin,
}

impl Scenario {
    fn select(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Option<Self> {
        let mut args = args.into_iter();
        match args.next() {
            None => Some(Self::Spheres),
            Some(option) if option.as_ref() == SPHERE_CUBE_OPTION && args.next().is_none() => {
                Some(Self::SphereCube)
            }
            Some(option) if option.as_ref() == CUBE_SPIN_OPTION && args.next().is_none() => {
                Some(Self::CubeSpin)
            }
            Some(_) => None,
        }
    }

    fn run(self) {
        match self {
            Self::Spheres => app::run_scenario(SphereCollisionPlugin::NAME, SphereCollisionPlugin),
            Self::CubeSpin => app::run_scenario(CubeSpinPlugin::NAME, CubeSpinPlugin),
            Self::SphereCube => {
                app::run_scenario(SphereCubeCollisionPlugin::NAME, SphereCubeCollisionPlugin)
            }
        }
    }
}

fn main() -> ExitCode {
    let Some(scenario) = Scenario::select(std::env::args_os().skip(1)) else {
        eprintln!("Usage: sandbox [{SPHERE_CUBE_OPTION}]");
        return ExitCode::FAILURE;
    };
    scenario.run();
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::{CUBE_SPIN_OPTION, SPHERE_CUBE_OPTION, Scenario};

    #[test]
    fn selects_a_scenario_from_valid_arguments() {
        assert_eq!(Scenario::select([] as [&str; 0]), Some(Scenario::Spheres));
        assert_eq!(
            Scenario::select([CUBE_SPIN_OPTION]),
            Some(Scenario::CubeSpin)
        );
        assert_eq!(
            Scenario::select([SPHERE_CUBE_OPTION]),
            Some(Scenario::SphereCube)
        );
    }

    #[test]
    fn rejects_unrecognized_or_extra_arguments() {
        assert_eq!(Scenario::select(["--unknown"]), None);
        assert_eq!(Scenario::select([SPHERE_CUBE_OPTION, "--extra"]), None);
    }
}
