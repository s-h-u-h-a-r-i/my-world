mod desktop;

use std::process::ExitCode;

fn main() -> ExitCode {
    match desktop::run(my_world_render::render_void) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("My World: {error}");
            ExitCode::FAILURE
        }
    }
}
