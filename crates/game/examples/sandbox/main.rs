mod app;
mod playback;
mod scenarios;
#[cfg(test)]
mod test_support;

use std::ffi::OsStr;

use bevy::prelude::{AppExit, Result};
use scenarios::{cube_spin, sphere_collision, sphere_cube_collision};

const SPHERE_CUBE_OPTION: &str = "--sphere-cube";
const CUBE_SPIN_OPTION: &str = "--cube-spin";

fn usage() -> String {
    let options = Scenario::OPTIONS.map(|(option, _)| option).join(" | ");
    format!("Usage: sandbox [{options}]")
}

#[derive(Debug, PartialEq, Eq)]
enum Scenario {
    Spheres,
    SphereCube,
    CubeSpin,
}

impl Scenario {
    const OPTIONS: [(&str, Self); 2] = [
        (SPHERE_CUBE_OPTION, Self::SphereCube),
        (CUBE_SPIN_OPTION, Self::CubeSpin),
    ];

    fn select(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Option<Self> {
        let mut args = args.into_iter();
        let Some(option) = args.next() else {
            return Some(Self::Spheres);
        };
        if args.next().is_some() {
            return None;
        }
        Self::OPTIONS
            .into_iter()
            .find_map(|(flag, scenario)| (option.as_ref() == flag).then_some(scenario))
    }

    fn run(self) -> Result<AppExit> {
        match self {
            Self::Spheres => app::run_scenario(sphere_collision::NAME, sphere_collision::install),
            Self::CubeSpin => app::run_scenario(cube_spin::NAME, cube_spin::install),
            Self::SphereCube => {
                app::run_scenario(sphere_cube_collision::NAME, sphere_cube_collision::install)
            }
        }
    }
}

fn main() -> AppExit {
    let Some(scenario) = Scenario::select(std::env::args_os().skip(1)) else {
        eprintln!("{}", usage());
        return AppExit::error();
    };
    match scenario.run() {
        Ok(exit) => exit,
        Err(error) => {
            eprint!("{error}");
            AppExit::error()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CUBE_SPIN_OPTION, SPHERE_CUBE_OPTION, Scenario, usage};

    #[test]
    fn usage_lists_both_selectable_options() {
        assert!(usage().contains(SPHERE_CUBE_OPTION));
        assert!(usage().contains(CUBE_SPIN_OPTION));
    }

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
