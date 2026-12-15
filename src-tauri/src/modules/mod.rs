pub mod account;
pub mod account_dashboard;
pub(crate) mod official;
pub(crate) mod statusline;
pub mod account_usage;
pub mod api_pricing;
#[cfg(test)]
pub(crate) mod app_identity;
#[cfg(test)]
pub(crate) mod app_hub;
#[cfg(target_os = "windows")]
#[cfg(test)]
pub(crate) mod app_state_recovery;
#[cfg(test)]
pub(crate) mod app_metadata_macos;
#[cfg(test)]
pub mod cli_credentials;
pub(crate) mod chrome_profiles;
pub mod config;
pub mod db;
#[cfg(test)]
pub mod device;
pub mod i18n;
#[cfg(test)]
pub mod integration;
#[cfg(target_os = "linux")]
#[cfg(test)]
pub mod linux_credentials;
#[cfg(target_os = "linux")]
pub mod linux_paths;
pub mod logger;
#[cfg(test)]
pub mod migration;
pub mod native_token_stats;
pub mod menu_bar_usage;
pub mod process;
pub mod quota_refresh;
pub mod tray;
pub mod version;

// Re-export commonly used functions to the top level of the modules namespace for easy external calling
pub use account::*;
pub use config::*;
// pub use device::*;

pub mod desktop;
pub mod menu_bar_projection;
#[cfg(target_os = "macos")]
pub mod native_menu;
pub mod auto_switch;
#[cfg(test)]
pub(crate) mod agent_activity;
pub mod updater;
