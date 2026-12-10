//! Command line. Invalid arguments return a nonzero code.
//! Implements: SSS029

use std::path::Path;

use clap::Parser;

use crate::config::{self, LoadStatus, Settings};
use crate::sampler::scheduler::RefreshSetting;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Parser)]
#[command(name = "rust-task-manager", version = VERSION, about = "Monitor processes and system resources")]
pub struct Cli {
    /// Refresh interval in milliseconds: 250, 500, 1000, 2000 or 5000.
    #[arg(long)]
    pub refresh_ms: Option<u64>,
    /// Delete the saved configuration and exit.
    #[arg(long)]
    pub reset_config: bool,
    /// Do not write configuration on exit.
    #[arg(long)]
    pub no_save_config: bool,
}

#[derive(Debug)]
pub enum CliOutcome {
    Run { settings: Settings, save: bool },
    Exit(i32),
}

pub fn decide(cli: &Cli, xdg: &Path) -> CliOutcome {
    let path = config::config_path(xdg);
    if cli.reset_config {
        match config::reset(&path) {
            Ok(()) => return CliOutcome::Exit(0),
            Err(e) => {
                eprintln!("reset failed: {e}");
                return CliOutcome::Exit(1);
            }
        }
    }
    let mut settings = match config::load(&path) {
        LoadStatus::Loaded(s) => s,
        LoadStatus::Defaulted { .. } => Settings::default(),
    };
    if let Some(ms) = cli.refresh_ms {
        match RefreshSetting::from_ms(ms) {
            Some(r) => settings.refresh = r,
            None => {
                eprintln!("invalid --refresh-ms {ms}");
                return CliOutcome::Exit(2);
            }
        }
    }
    CliOutcome::Run {
        settings,
        save: !cli.no_save_config,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_and_invalid_refresh() {
        // T-038
        let help = Cli::try_parse_from(["rust-task-manager", "--help"]);
        assert!(help.is_err());
        let ver = Cli::try_parse_from(["rust-task-manager", "--version"]);
        assert!(ver.is_err());
        let bad = Cli::try_parse_from(["rust-task-manager", "--refresh-ms", "nope"]);
        assert!(bad.is_err());
        let dir = tempfile::tempdir().unwrap();
        let cli = Cli::try_parse_from(["rust-task-manager", "--refresh-ms", "9"]).unwrap();
        assert!(matches!(decide(&cli, dir.path()), CliOutcome::Exit(2)));
        let cli = Cli::try_parse_from(["rust-task-manager", "--no-save-config"]).unwrap();
        match decide(&cli, dir.path()) {
            CliOutcome::Run { save, .. } => assert!(!save),
            CliOutcome::Exit(_) => panic!("exit"),
        }
        let path = config::config_path(dir.path());
        config::store(&path, &Settings::default()).unwrap();
        let cli = Cli::try_parse_from(["rust-task-manager", "--reset-config"]).unwrap();
        assert!(matches!(decide(&cli, dir.path()), CliOutcome::Exit(0)));
        assert!(!path.exists());
    }
}
