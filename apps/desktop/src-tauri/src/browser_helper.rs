//! The page engine's child processes on macOS, packaged as the `Rollive Helper` apps.

fn main() {
    std::process::exit(rollive_desktop::browser::run_subprocess().unwrap_or(1));
}
