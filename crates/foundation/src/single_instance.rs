//! Single-instance Unix domain socket guard so launching a MacSuites app twice
//! wakes and focuses the already-running Menu Bar instance instead of spawning a duplicate.

use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;

/// Returns the socket path under `~/Library/Application Support/<app_dir>/<socket_name>`.
pub fn socket_path(app_dir: &str, socket_name: &str) -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join(app_dir)
        .join(socket_name)
}

/// Attempts to wake an existing instance listening on `path`.
/// Returns `true` if a live instance accepted the `"SHOW"` signal.
pub fn try_wake_existing(path: &PathBuf) -> bool {
    if let Ok(mut stream) = UnixStream::connect(path) {
        let _ = stream.write_all(b"SHOW");
        let _ = stream.flush();
        return true;
    }
    false
}

/// Spawns a background listener thread on `path` that invokes `on_wake` whenever a second
/// launch signals `"SHOW"`.
pub fn spawn_listener<F>(path: PathBuf, on_wake: F)
where
    F: Fn() + Send + 'static,
{
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::remove_file(&path);
    let Ok(listener) = UnixListener::bind(&path) else {
        return;
    };
    std::thread::spawn(move || {
        for conn in listener.incoming() {
            let Ok(mut stream) = conn else { continue };
            let mut buf = [0u8; 32];
            if let Ok(n) = stream.read(&mut buf) {
                let msg = std::str::from_utf8(&buf[..n]).unwrap_or("").trim();
                if msg == "SHOW" || msg.is_empty() {
                    on_wake();
                }
            }
        }
    });
}
