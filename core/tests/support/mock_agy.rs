//! Test-only stand-in for `agy --version`.
//!
//! Behaviour is chosen by the executable's file stem so tests can copy the
//! binary to a temp name without changing the environment:
//! `hang` sleeps forever, `flood` writes 2 MiB to stderr and fails, anything
//! else prints a normal version.

use std::io::Write;
use std::time::Duration;

fn main() {
    let stem = std::env::current_exe()
        .ok()
        .and_then(|path| {
            path.file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
        })
        .unwrap_or_default();

    if stem.contains("hang") {
        loop {
            std::thread::sleep(Duration::from_secs(60));
        }
    }

    if stem.contains("flood") {
        let chunk = [b'x'; 8192];
        let mut stderr = std::io::stderr().lock();
        let mut written = 0usize;
        while written < 2 * 1024 * 1024 {
            if stderr.write_all(&chunk).is_err() {
                break;
            }
            written += chunk.len();
        }
        let _ = stderr.flush();
        std::process::exit(1);
    }

    println!("agy 1.2.3");
}
