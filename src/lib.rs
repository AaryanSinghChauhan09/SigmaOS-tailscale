#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS Tailscale integration component
//!
//! Wraps the Tailscale client: detects the `tailscale`/`tailscaled`
//! binaries, reports the client version, runs `tailscale status`, and
//! manages the `/var/lib/tailscale` state directory.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Errors returned by Tailscale operations.
#[derive(Debug)]
pub enum TailscaleError {
    /// The `tailscale` binary could not be found.
    NotInstalled,
    /// A `tailscale` invocation failed or returned non-zero.
    CommandFailed(String),
    /// A filesystem or process operation failed.
    Io(std::io::Error),
}

impl std::fmt::Display for TailscaleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotInstalled => write!(
                f,
                "tailscale not installed (looked for 'tailscale'/'tailscaled' on PATH)"
            ),
            Self::CommandFailed(msg) => write!(f, "tailscale command failed: {msg}"),
            Self::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for TailscaleError {}

impl From<std::io::Error> for TailscaleError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Result alias for Tailscale operations.
pub type TailscaleResult<T> = Result<T, TailscaleError>;

/// Tailscale configuration
#[derive(Debug, Clone)]
pub struct TailscaleConfig {
    pub config_path: PathBuf,
    pub state_path: PathBuf,
}

impl Default for TailscaleConfig {
    fn default() -> Self {
        Self {
            config_path: PathBuf::from("/etc/tailscale"),
            state_path: PathBuf::from("/var/lib/tailscale"),
        }
    }
}

impl TailscaleConfig {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_config_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.config_path = path.into();
        self
    }
    pub fn with_state_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.state_path = path.into();
        self
    }

    /// Whether the state directory exists (daemon has run at least once).
    pub fn state_present(&self) -> bool {
        self.state_path.is_dir()
    }

    /// List files directly inside the state directory.
    /// Missing directory yields an empty list.
    pub fn list_state_files(&self) -> TailscaleResult<Vec<PathBuf>> {
        let mut out = Vec::new();
        if !self.state_path.is_dir() {
            return Ok(out);
        }
        for entry in std::fs::read_dir(&self.state_path)? {
            let path = entry?.path();
            if path.is_file() {
                out.push(path);
            }
        }
        out.sort();
        Ok(out)
    }
}

/// A located Tailscale installation.
#[derive(Debug, Clone)]
pub struct Tailscale {
    cli: PathBuf,
}

impl Tailscale {
    /// Detect the `tailscale` CLI on PATH (fall back to `tailscaled`).
    pub fn detect() -> TailscaleResult<Self> {
        for name in ["tailscale", "tailscaled"] {
            if let Ok(path) = find_on_path(name) {
                return Ok(Self { cli: path });
            }
        }
        Err(TailscaleError::NotInstalled)
    }

    /// Whether Tailscale is installed.
    pub fn is_installed() -> bool {
        Self::detect().is_ok()
    }

    /// Path to the resolved CLI binary.
    pub fn cli_path(&self) -> &Path {
        &self.cli
    }

    /// Query `tailscale version` and return the first non-empty line.
    pub fn version(&self) -> TailscaleResult<String> {
        let output = Command::new(&self.cli).arg("version").output()?;
        let text = String::from_utf8_lossy(&output.stdout);
        text.lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(str::to_owned)
            .ok_or(TailscaleError::NotInstalled)
    }

    /// Run `tailscale status` and return raw output.
    pub fn status(&self) -> TailscaleResult<String> {
        self.run(&["status"])
    }

    /// Bring the tailnet up (`tailscale up` plus extra args like
    /// `--auth-key`, `--hostname`).
    pub fn up(&self, extra: &[&str]) -> TailscaleResult<String> {
        let mut args = vec!["up"];
        args.extend_from_slice(extra);
        self.run(&args)
    }

    /// Disconnect from the tailnet (`tailscale down`).
    pub fn down(&self) -> TailscaleResult<String> {
        self.run(&["down"])
    }

    fn run(&self, args: &[&str]) -> TailscaleResult<String> {
        let output = Command::new(&self.cli).args(args).output()?;
        if !output.status.success() {
            return Err(TailscaleError::CommandFailed(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}

fn find_on_path(name: &str) -> std::io::Result<PathBuf> {
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!("{name} not found on PATH"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default_paths() {
        let config = TailscaleConfig::new();
        assert_eq!(config.config_path, PathBuf::from("/etc/tailscale"));
        assert_eq!(config.state_path, PathBuf::from("/var/lib/tailscale"));
    }

    #[test]
    fn test_state_present_and_list() {
        let tmp = std::env::temp_dir().join(format!("ts-state-{}", std::process::id()));
        let config = TailscaleConfig::new().with_state_path(&tmp);
        assert!(!config.state_present());
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("tailscaled.state"), b"x").unwrap();
        std::fs::create_dir_all(tmp.join("subdir")).unwrap();
        assert!(config.state_present());
        let files = config.list_state_files().unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].file_name().unwrap(), "tailscaled.state");
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn test_missing_state_empty() {
        let config = TailscaleConfig::new().with_state_path("/nonexistent/ts-state-xyz");
        assert!(!config.state_present());
        assert!(config.list_state_files().unwrap().is_empty());
    }

    #[test]
    fn test_builder_methods() {
        let config = TailscaleConfig::new()
            .with_config_path("/a")
            .with_state_path("/b");
        assert_eq!(config.config_path, PathBuf::from("/a"));
        assert_eq!(config.state_path, PathBuf::from("/b"));
    }
}
