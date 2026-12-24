//! Finding the Antigravity CLI (`agy`) and describing how to install it.
//!
//! The installer is never run by this crate: [`INSTALL_COMMANDS`] is data for
//! the app to show (or run only after the user agrees).

use std::env;
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::thread;
use std::time::{Duration, Instant};

use thiserror::Error;

use crate::process::{ProcessTree, hidden_command};

/// Maximum bytes kept from each of `agy --version`'s stdout and stderr;
/// anything beyond is drained and discarded.
pub const VERSION_OUTPUT_LIMIT: usize = 64 * 1024;

/// How long to wait for the output of a child that already ended.
const READER_GRACE: Duration = Duration::from_secs(1);

/// Default time `agy --version` may run before it is killed.
pub const VERSION_TIMEOUT: Duration = Duration::from_secs(5);

/// The subcommand that starts the ACP server.
pub const ACP_SUBCOMMAND: &str = "acp";

/// Where the official docs live.
pub const DOCS_URL: &str = "https://antigravity.google/docs/getting-started";

/// Operating system an install command applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallOs {
    Windows,
    MacOs,
    Linux,
}

/// One official install command, kept as data with its source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallCommand {
    pub os: InstallOs,
    /// Shell the command is written for, e.g. `"PowerShell"`.
    pub shell: &'static str,
    pub command: &'static str,
    /// Documentation page the command was copied from.
    pub source: &'static str,
}

/// Official install commands published by Google.
///
/// Source: <https://antigravity.google/docs/getting-started> (CLI setup) and
/// <https://antigravity.google/docs/install> (installer flags).
pub const INSTALL_COMMANDS: &[InstallCommand] = &[
    InstallCommand {
        os: InstallOs::Windows,
        shell: "PowerShell",
        command: "irm https://antigravity.google/cli/install.ps1 | iex",
        source: DOCS_URL,
    },
    InstallCommand {
        os: InstallOs::Windows,
        shell: "Command Prompt",
        command: "curl -fsSL https://antigravity.google/cli/install.cmd -o install.cmd && install.cmd && del install.cmd",
        source: DOCS_URL,
    },
    InstallCommand {
        os: InstallOs::MacOs,
        shell: "sh",
        command: "curl -fsSL https://antigravity.google/cli/install.sh | bash",
        source: DOCS_URL,
    },
    InstallCommand {
        os: InstallOs::Linux,
        shell: "sh",
        command: "curl -fsSL https://antigravity.google/cli/install.sh | bash",
        source: DOCS_URL,
    },
];

/// Google's Unix command, made safe to run unattended: it falls back to `wget`
/// (a default Ubuntu desktop may lack `curl`), and downloads the whole script
/// before running it, so a failed or empty download is a failure.
const UNIX_INSTALL: &str = r#"url=https://antigravity.google/cli/install.sh
if command -v curl >/dev/null 2>&1; then script=$(curl -fsSL "$url") || exit 1
else script=$(wget -qO- "$url") || exit 1
fi
[ -n "$script" ] || exit 1
printf '%s\n' "$script" | bash"#;

/// Run Google's own installer for this system and wait for it. Call this only
/// after the user pressed a button that says so.
pub fn install() -> Result<(), AgyError> {
    let mut command = if cfg!(windows) {
        let mut command = hidden_command(Path::new("powershell"));
        command.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command"]);
        command
    } else {
        let mut command = hidden_command(Path::new("sh"));
        command.arg("-c");
        command
    };
    let script = if cfg!(windows) {
        install_commands_for_current_os()[0].command
    } else {
        UNIX_INSTALL
    };
    let status = command
        .arg(script)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(AgyError::Spawn)?;
    // The scripts can report success without leaving a program behind.
    if status.success() && find_agy().is_ok() {
        Ok(())
    } else {
        Err(AgyError::InstallFailed)
    }
}

/// Default install locations documented by Google.
///
/// `~/.local/bin/agy` is the documented Unix default. On Windows the installer
/// observed on a real machine wrote `%LOCALAPPDATA%\agy\bin\agy.exe`.
pub fn default_install_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if cfg!(windows) {
        if let Some(local) = env::var_os("LOCALAPPDATA") {
            paths.push(PathBuf::from(local).join("agy").join("bin").join("agy.exe"));
        }
        paths.push(PathBuf::from(r"C:\Program Files\agy\agy.exe"));
    } else {
        if let Some(home) = home_dir() {
            paths.push(home.join(".local").join("bin").join("agy"));
        }
        paths.push(PathBuf::from("/usr/local/bin/agy"));
    }
    paths
}

/// The install commands that apply to the current operating system.
pub fn install_commands_for_current_os() -> Vec<&'static InstallCommand> {
    INSTALL_COMMANDS
        .iter()
        .filter(|c| c.os == current_os())
        .collect()
}

/// The current operating system, as far as install commands care.
pub fn current_os() -> InstallOs {
    if cfg!(windows) {
        InstallOs::Windows
    } else if cfg!(target_os = "macos") {
        InstallOs::MacOs
    } else {
        InstallOs::Linux
    }
}

/// All executable names to try on `PATH` for the current platform.
fn executable_names() -> Vec<OsString> {
    if cfg!(windows) {
        let exts = env::var_os("PATHEXT")
            .map(|v| v.to_string_lossy().into_owned())
            .unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".to_string());
        let mut names = Vec::new();
        for ext in exts.split(';').filter(|e| !e.is_empty()) {
            names.push(OsString::from(format!("agy{}", ext.to_ascii_lowercase())));
        }
        names.push(OsString::from("agy"));
        names
    } else {
        vec![OsString::from("agy")]
    }
}

/// Find `agy`: first on `PATH`, then in the documented default folders.
pub fn find_agy() -> Result<PathBuf, AgyError> {
    if let Some(path) = find_on_path() {
        return Ok(path);
    }
    for candidate in default_install_paths() {
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(AgyError::NotInstalled)
}

fn find_on_path() -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    let names = executable_names();
    env::split_paths(&path)
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|candidate| candidate.is_file())
}

fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("USERPROFILE").map(PathBuf::from))
}

/// Read the version of the `agy` at `path` by running `agy --version`.
///
/// This is the only `agy` invocation the core ever makes on its own. It is
/// killed after [`VERSION_TIMEOUT`] and its output is capped at
/// [`VERSION_OUTPUT_LIMIT`] bytes per stream.
pub fn agy_version(path: &Path) -> Result<String, AgyError> {
    agy_version_with_timeout(path, VERSION_TIMEOUT)
}

/// Like [`agy_version`] with an explicit timeout.
pub fn agy_version_with_timeout(path: &Path, timeout: Duration) -> Result<String, AgyError> {
    let mut child = hidden_command(path)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(AgyError::Spawn)?;
    let tree = ProcessTree::attach(&child).ok();
    let stdout_reader = child.stdout.take().map(spawn_bounded_reader);
    let stderr_reader = child.stderr.take().map(spawn_bounded_reader);

    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(10));
            }
            Ok(None) => {
                kill_child(&mut child, tree.as_ref());
                ProcessTree::close(tree);
                join_reader(stdout_reader);
                join_reader(stderr_reader);
                return Err(AgyError::Timeout { timeout });
            }
            Err(err) => {
                kill_child(&mut child, tree.as_ref());
                ProcessTree::close(tree);
                join_reader(stdout_reader);
                join_reader(stderr_reader);
                return Err(AgyError::Spawn(err));
            }
        }
    };
    // Closing the job/group also cleans up any lingering descendant holding
    // the output pipes open.
    if let Some(tree) = &tree {
        let _ = tree.kill();
    }
    ProcessTree::close(tree);
    let stdout = join_reader(stdout_reader);
    let stderr = join_reader(stderr_reader);

    if !status.success() {
        return Err(AgyError::VersionFailed {
            status: status.to_string(),
            stderr: String::from_utf8_lossy(&stderr).trim().to_string(),
        });
    }
    let stdout = String::from_utf8_lossy(&stdout);
    let version = parse_version(&stdout).ok_or(AgyError::VersionFailed {
        status: "0".into(),
        stderr: format!("unexpected --version output: {stdout:?}"),
    })?;
    Ok(version.to_string())
}

fn kill_child(child: &mut std::process::Child, tree: Option<&ProcessTree>) {
    if let Some(tree) = tree {
        let _ = tree.kill();
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn spawn_bounded_reader(mut reader: impl Read + Send + 'static) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut kept = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            match reader.read(&mut chunk) {
                Ok(0) => break,
                Ok(read) => {
                    // Keep at most VERSION_OUTPUT_LIMIT bytes but keep draining
                    // so a chatty child never blocks on a full pipe.
                    let room = VERSION_OUTPUT_LIMIT.saturating_sub(kept.len());
                    if room > 0 {
                        let take = room.min(read);
                        kept.extend_from_slice(&chunk[..take]);
                    }
                }
                Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
        kept
    })
}

fn join_reader(handle: Option<thread::JoinHandle<Vec<u8>>>) -> Vec<u8> {
    let Some(handle) = handle else {
        return Vec::new();
    };
    // A descendant that escaped the job may keep the pipe open for ever.
    let deadline = Instant::now() + READER_GRACE;
    while !handle.is_finished() {
        if Instant::now() >= deadline {
            return Vec::new();
        }
        thread::sleep(Duration::from_millis(5));
    }
    handle.join().unwrap_or_default()
}

/// Extract the version token from `agy --version` output.
pub fn parse_version(stdout: &str) -> Option<&str> {
    let token = stdout.split_whitespace().find(|t| {
        t.chars().any(|c| c.is_ascii_digit()) && t.chars().all(|c| c.is_ascii_digit() || c == '.')
    })?;
    (!token.is_empty()).then_some(token)
}

/// Why `agy` could not be found or queried.
#[derive(Debug, Error)]
pub enum AgyError {
    #[error("the Antigravity CLI (`agy`) is not installed")]
    NotInstalled,
    #[error("could not start agy: {0}")]
    Spawn(#[source] std::io::Error),
    #[error("agy --version failed ({status}): {stderr}")]
    VersionFailed { status: String, stderr: String },
    #[error("agy --version timed out after {timeout:?}")]
    Timeout { timeout: Duration },
    #[error("the installer did not leave agy on this computer")]
    InstallFailed,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_version_output() {
        assert_eq!(parse_version("1.6.3\n"), Some("1.6.3"));
        assert_eq!(parse_version("agy 1.6.3 (build 7)\n"), Some("1.6.3"));
        assert_eq!(parse_version("no version here"), None);
    }

    #[test]
    fn install_commands_are_sourced_data() {
        assert!(INSTALL_COMMANDS.len() >= 3);
        for cmd in INSTALL_COMMANDS {
            assert!(!cmd.command.is_empty());
            assert!(cmd.source.starts_with("https://"));
        }
        assert!(INSTALL_COMMANDS.iter().any(|c| c.os == InstallOs::Windows));
        assert!(INSTALL_COMMANDS.iter().any(|c| c.os == InstallOs::Linux));
    }

    /// Runs the Unix install script with only the given fake tools on `PATH`.
    #[cfg(unix)]
    fn run_install_with(tools: &[(&str, &str)]) -> bool {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        for (name, body) in tools {
            let path = dir.path().join(name);
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        std::process::Command::new("/bin/sh")
            .args(["-c", UNIX_INSTALL])
            .env("PATH", dir.path())
            .status()
            .unwrap()
            .success()
    }

    #[cfg(unix)]
    #[test]
    fn unix_install_needs_a_downloaded_script() {
        // Succeeds only when it receives the downloaded script.
        let bash = ("bash", r#"read -r line && [ "$line" = installer ]"#);
        let ok = "echo installer";
        assert!(run_install_with(&[("curl", ok), bash]));
        assert!(run_install_with(&[("wget", ok), bash]));
        assert!(!run_install_with(&[("curl", "exit 22"), bash]));
        assert!(!run_install_with(&[("wget", "exit 4"), bash]));
        assert!(!run_install_with(&[("curl", "true"), ("bash", "true")]));
        assert!(!run_install_with(&[("bash", "true")]));
    }

    #[test]
    fn default_paths_match_platform() {
        let paths = default_install_paths();
        assert!(!paths.is_empty());
        if cfg!(windows) {
            assert!(paths[0].to_string_lossy().ends_with("agy.exe"));
        } else {
            assert!(
                paths[0].to_string_lossy().ends_with(".local/bin/agy")
                    || paths[0].to_string_lossy().ends_with(".local\\bin\\agy")
            );
        }
    }
}
