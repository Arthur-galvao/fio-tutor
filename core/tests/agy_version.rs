//! Tests for `agy --version` timeout, kill and output bound using a mock binary.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use tutor_core::agy::{AgyError, VERSION_OUTPUT_LIMIT, agy_version, agy_version_with_timeout};

/// Windows runs a plain copy.
#[cfg(not(unix))]
fn prepare(source: &Path, destination: &Path) {
    std::fs::copy(source, destination).expect("copy mock agy");
}

/// On Unix a child forked by a parallel test would inherit this process's write
/// handle on the copy, and running it then fails with "Text file busy". So
/// another process does the writing. A link would not do: the mock picks its
/// behaviour from `current_exe`, which resolves symlinks, and a hard link cannot
/// cross filesystems.
#[cfg(unix)]
fn prepare(source: &Path, destination: &Path) {
    let status = std::process::Command::new("cp")
        .arg(source)
        .arg(destination)
        .status()
        .expect("run cp");
    assert!(status.success(), "copy mock agy");
}

fn copy_mock(dir: &Path, stem: &str) -> PathBuf {
    let source = PathBuf::from(env!("CARGO_BIN_EXE_mock-agy"));
    let file_name = if cfg!(windows) {
        format!("{stem}.exe")
    } else {
        stem.to_string()
    };
    let destination = dir.join(file_name);
    prepare(&source, &destination);
    destination
}

#[test]
fn reads_version_from_the_mock_binary() {
    let dir = tempfile::tempdir().unwrap();
    let binary = copy_mock(dir.path(), "mock-agy-ok");
    assert_eq!(agy_version(&binary).unwrap(), "1.2.3");
}

#[test]
fn timeout_kills_a_hanging_agy() {
    let dir = tempfile::tempdir().unwrap();
    let binary = copy_mock(dir.path(), "mock-agy-hang");
    let started = Instant::now();
    let err = agy_version_with_timeout(&binary, Duration::from_millis(200)).unwrap_err();
    assert!(matches!(err, AgyError::Timeout { .. }), "{err:?}");
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn output_is_bounded_for_a_flooding_agy() {
    let dir = tempfile::tempdir().unwrap();
    let binary = copy_mock(dir.path(), "mock-agy-flood");
    let started = Instant::now();
    let err = agy_version_with_timeout(&binary, Duration::from_secs(5)).unwrap_err();
    assert!(matches!(err, AgyError::VersionFailed { .. }), "{err:?}");
    if let AgyError::VersionFailed { stderr, .. } = &err {
        assert!(
            stderr.len() <= VERSION_OUTPUT_LIMIT,
            "stderr kept {} bytes, limit {VERSION_OUTPUT_LIMIT}",
            stderr.len()
        );
        assert_eq!(stderr.len(), VERSION_OUTPUT_LIMIT);
    }
    assert!(started.elapsed() < Duration::from_secs(3));
}
