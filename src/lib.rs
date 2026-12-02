#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS Tailscale integration component
//!
//! Provides Tailscale VPN configuration and management for SigmaOS.

use std::path::PathBuf;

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
}

/// Check if Tailscale is installed
pub fn is_tailscale_installed() -> bool {
    std::process::Command::new("tailscale")
        .arg("--version")
        .output()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tailscale_config_default() {
        let config = TailscaleConfig::new();
        assert_eq!(config.config_path, PathBuf::from("/etc/tailscale"));
    }
}
