//! Retain historical preferences for local display. No scheduler or credential writer.
use crate::modules::account;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
const CONFIG_FILE: &str = "auto_switch.json";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Wait,
    Stop,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strategy {
    RoundRobin,
    #[default]
    Priority,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    #[default]
    #[serde(alias = "all")]
    App,
    #[serde(alias = "desktop")]
    AppCli,
    Ide,
    Vscode,
}
impl Target {
    pub fn argument(self) -> Option<&'static str> {
        match self {
            Self::App => Some("all"),
            Self::AppCli => Some("app"),
            Self::Ide => Some("ide"),
            Self::Vscode => Some("vscode"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub enabled: bool,
    pub mode: Mode,
    pub strategy: Strategy,
    pub reserve_percentage: u8,
    pub candidate_min_percentage: u8,
    pub monitored_model: String,
    pub candidate_account_ids: Vec<String>,
    pub target: Target,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: Mode::Wait,
            strategy: Strategy::Priority,
            reserve_percentage: 10,
            candidate_min_percentage: 30,
            monitored_model: "all".into(),
            candidate_account_ids: vec![],
            target: Target::AppCli,
        }
    }
}
impl Config {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if !(1..=98).contains(&self.reserve_percentage)
            || self.candidate_min_percentage <= self.reserve_percentage
            || self.candidate_min_percentage > 100
        {
            return Err("Choose a reserve from 1–98% and a candidate minimum above the reserve, up to 100%.".into());
        }
        if self.candidate_account_ids.len() > 100 || self.monitored_model.len() > 200 {
            return Err("Select no more than 100 candidate accounts.".into());
        }
        let mut ids = HashSet::new();
        if self
            .candidate_account_ids
            .iter()
            .any(|id| id.is_empty() || !ids.insert(id))
        {
            return Err("Candidate accounts must be unique.".into());
        }
        if self.enabled && self.candidate_account_ids.is_empty() {
            return Err("Choose at least one allowed backup account before enabling.".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessState {
    Closed,
    Running,
    #[default]
    Unknown,
}
#[derive(Clone, Debug, Serialize)]
pub struct Status {
    pub phase: String,
    pub reason: Option<String>,
    pub source_account_id: Option<String>,
    pub source_email: Option<String>,
    pub target_account_id: Option<String>,
    pub target_email: Option<String>,
    pub remaining_percentage: Option<f64>,
    pub pending_id: Option<String>,
    pub mode: Mode,
    pub process_state: ProcessState,
    pub last_checked: Option<i64>,
}
impl Default for Status {
    fn default() -> Self {
        Self {
            phase: "disabled".into(),
            reason: None,
            source_account_id: None,
            source_email: None,
            target_account_id: None,
            target_email: None,
            remaining_percentage: None,
            pending_id: None,
            mode: Mode::Wait,
            process_state: ProcessState::Unknown,
            last_checked: None,
        }
    }
}
pub(crate) fn read_config_at(root: &std::path::Path) -> Result<Config, String> {
    match std::fs::read(root.join(CONFIG_FILE)) {
        Ok(bytes) => {
            let mut c: Config = serde_json::from_slice(&bytes)
                .map_err(|_| "Cannot read auto-switch settings.".to_string())?;
            c.enabled = false;
            c.validate()?;
            Ok(c)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
        Err(_) => Err("Cannot read auto-switch settings.".into()),
    }
}

/// Compare and replace under the same OS lock as credential commits. A stale editor
/// must reload instead of silently overwriting settings saved by another client.
pub(crate) fn save_config_at(
    root: &std::path::Path,
    expected: &Config,
    config: &Config,
) -> Result<(), String> {
    if config.enabled {
        return Err("official_login_required".into());
    }
    config.validate()?;
    let _switch = crate::cli::SwitchLock::acquire(root)?;
    if read_config_at(root)? != *expected {
        return Err("auto_switch_settings_changed".into());
    }
    let bytes = serde_json::to_vec_pretty(config).map_err(|_| "Cannot encode settings.")?;
    crate::utils::fs::write_atomic(root.join(CONFIG_FILE), &bytes)
        .map_err(|_| "Cannot save auto-switch settings.")?;
    Ok(())
}

#[tauri::command]
pub fn get_auto_switch_config(_app: tauri::AppHandle) -> Result<Config, String> {
    read_config_at(&account::get_data_dir()?)
}
#[tauri::command]
pub fn set_auto_switch_config(app: tauri::AppHandle, config: Config) -> Result<Config, String> {
    let previous = get_auto_switch_config(app)?;
    save_config_at(&account::get_data_dir()?, &previous, &config)?;
    Ok(config)
}
#[tauri::command]
pub fn get_auto_switch_status(_app: tauri::AppHandle) -> Result<Status, String> {
    Ok(Status::default())
}
#[tauri::command]
pub fn cancel_auto_switch(app: tauri::AppHandle, pending_id: String) -> Result<Status, String> {
    drop(pending_id);
    get_auto_switch_status(app)
}
#[tauri::command]
pub async fn check_auto_switch_now() -> Result<Status, String> {
    Err("official_login_required".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_enabled_configuration_cannot_schedule_or_be_reenabled() {
        let root = tempfile::tempdir().unwrap();
        let old = Config {
            enabled: true,
            candidate_account_ids: vec!["A".into()],
            ..Config::default()
        };
        let path = root.path().join(CONFIG_FILE);
        let bytes = serde_json::to_vec(&old).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        let effective = read_config_at(root.path()).unwrap();
        assert!(!effective.enabled);
        assert_eq!(effective.candidate_account_ids, old.candidate_account_ids);
        assert!(save_config_at(root.path(), &effective, &old).is_err());
        assert_eq!(std::fs::read(path).unwrap(), bytes);
        let edited = Config {
            reserve_percentage: 15,
            ..effective.clone()
        };
        save_config_at(root.path(), &effective, &edited).unwrap();
        assert!(save_config_at(root.path(), &effective, &effective).is_err());
    }
}
