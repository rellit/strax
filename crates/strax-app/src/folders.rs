//! Where Strax keeps its files: the configuration folder (`settings.toml`,
//! later themes) and the data folder (session, recovery copies). The folders
//! follow the conventions of each system (etcetera); the environment
//! variables `STRAX_CONFIG_DIR` and `STRAX_DATA_DIR` replace them, for tests,
//! benchmarks and portable use.

use std::env;
use std::path::PathBuf;

use etcetera::app_strategy::{AppStrategy, AppStrategyArgs};

use crate::sftp::RemoteFolders;
use crate::{paths, recovery};

/// Replaces the configuration folder.
pub const CONFIG_VARIABLE: &str = "STRAX_CONFIG_DIR";
/// Replaces the data folder (and with it the place of the single-instance
/// file, so a test instance never meets the user's running Strax).
pub const DATA_VARIABLE: &str = "STRAX_DATA_DIR";

/// The folders of the current user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folders {
    /// Settings and themes; files people edit.
    pub config: PathBuf,
    /// Session and recovery copies; files Strax writes.
    pub data: PathBuf,
    /// A folder that lives as long as the login (`XDG_RUNTIME_DIR`), if the
    /// system has one and the data folder is not replaced.
    pub runtime: Option<PathBuf>,
}

impl Folders {
    /// The folders for the application `name` (e.g. "Strax"): Linux
    /// `~/.config/strax` and `~/.local/share/strax`, Windows
    /// `%APPDATA%\Strax\config` and `…\data`, macOS `~/Library/Preferences/Strax`
    /// and `~/Library/Application Support/Strax`. `None` when the system
    /// names no home folder and nothing replaces them. Only reads the
    /// environment; nothing is created.
    pub fn locate(name: &str) -> Option<Self> {
        let replaced = |variable: &str| {
            env::var_os(variable)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        };
        let config = replaced(CONFIG_VARIABLE);
        let data = replaced(DATA_VARIABLE);
        if let (Some(config), Some(data)) = (&config, &data) {
            return Some(Self::at(config.clone(), data.clone()));
        }
        let strategy = etcetera::app_strategy::choose_native_strategy(AppStrategyArgs {
            top_level_domain: String::new(),
            author: String::new(),
            app_name: name.to_string(),
        })
        .ok();
        let runtime = match (&data, &strategy) {
            (None, Some(strategy)) => strategy.runtime_dir(),
            _ => None,
        };
        Some(Self {
            config: config.or_else(|| strategy.as_ref().map(AppStrategy::config_dir))?,
            data: data.or_else(|| strategy.as_ref().map(AppStrategy::data_dir))?,
            runtime,
        })
    }

    /// Given folders, without a runtime folder (tests, benchmarks).
    pub fn at(config: PathBuf, data: PathBuf) -> Self {
        Self {
            config,
            data,
            runtime: None,
        }
    }

    /// `settings.toml` in the configuration folder.
    pub fn settings_file(&self) -> PathBuf {
        self.config.join("settings.toml")
    }

    /// `session.toml` in the data folder.
    pub fn session_file(&self) -> PathBuf {
        self.data.join("session.toml")
    }

    /// Where copies of files on a server lie, and the marks of copies not
    /// sent yet (GOAL.md, M22). The data folder as an identity, so the
    /// copies of open tabs are found below it.
    pub fn remote_folders(&self) -> RemoteFolders {
        RemoteFolders::below(&paths::identity(&self.data))
    }

    /// The folder with the recovery copies of unsaved tabs.
    pub fn recovery_dir(&self) -> PathBuf {
        self.data.join(recovery::FOLDER)
    }

    /// The named sessions (GOAL.md, M31), one file each.
    pub fn sessions_dir(&self) -> PathBuf {
        self.data.join("sessions")
    }

    /// Where a running Strax tells a second start how to reach it.
    pub fn instance_file(&self) -> PathBuf {
        self.runtime.as_ref().unwrap_or(&self.data).join("instance")
    }
}
