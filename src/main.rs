#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
fn main() -> std::io::Result<()> {
    windows::run()
}

#[cfg(not(target_os = "windows"))]
fn main() -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "My World currently targets Windows.",
    ))
}
