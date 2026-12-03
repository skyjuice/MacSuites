//! MacSuites Single Launcher entry point.

mod ui;

use macsuites_foundation::single_instance;

const APP_DATA_DIR: &str = "MacSuites";
const SOCKET_NAME: &str = "macsuites.sock";

fn main() {
    let start_hidden = std::env::args().any(|arg| arg == "--background" || arg == "--hidden");
    let sock = single_instance::socket_path(APP_DATA_DIR, SOCKET_NAME);

    // If another MacSuites Launcher instance is already running, wake it and exit cleanly.
    if single_instance::try_wake_existing(&sock) {
        return;
    }

    if let Err(err) = ui::run(start_hidden, sock) {
        eprintln!("MacSuites Launcher error: {err}");
        std::process::exit(1);
    }
}
