use crate::models::{Account, AppConfig};
use crate::modules;
use tauri::Emitter;

/// 列出所有账号
#[tauri::command]
pub async fn list_accounts() -> Result<Vec<Account>, String> {
    tokio::task::spawn_blocking(|| modules::list_accounts().map(|rows|
        rows.into_iter().map(modules::official::public_record).collect()))
        .await.map_err(|_| "account_list_failed".to_string())?
}

/// Read-only, credential-free account dashboard with explicit index/read counts.
#[tauri::command]
pub async fn get_account_dashboard_snapshot(
) -> Result<modules::account_dashboard::DashboardSnapshot, String> {
    tokio::task::spawn_blocking(modules::account_dashboard::snapshot)
        .await
        .map_err(|_| "dashboard_task_failed".to_string())?
}

/// The recorded selection is historical, never proof of a live session.
#[tauri::command]
pub async fn get_menu_bar_snapshot(
) -> Result<modules::account_dashboard::DashboardSnapshot, String> {
    get_account_dashboard_snapshot().await
}

#[tauri::command]
pub async fn set_menu_bar_preferences(
    app: tauri::AppHandle,
    quota_scope: Option<crate::models::config::MenuBarQuotaScope>,
    patch: Option<crate::models::config::MenuBarPreferencesPatch>,
) -> Result<crate::models::config::MenuBarPreferences, String> {
    let mut patch = patch.unwrap_or_default();
    if let Some(scope) = quota_scope { patch.quota_scope = Some(scope); }
    let preferences = tokio::task::spawn_blocking(move || modules::config::set_menu_bar_preferences(patch))
        .await.map_err(|_| "settings_task_failed".to_string())??;
    app.emit("menubar://preferences-updated", &preferences).map_err(|e| e.to_string())?;
    app.emit("config://updated", ()).map_err(|e| e.to_string())?;
    Ok(preferences)
}

/// Save dashboard card selection and order without overwriting other settings.
#[tauri::command]
pub async fn set_dashboard_cards(cards: Vec<String>, order: Option<Vec<String>>) -> Result<crate::models::config::DashboardPreferences, String> {
    tokio::task::spawn_blocking(move || modules::config::set_dashboard_cards(cards, order))
        .await.map_err(|error| error.to_string())?
}

/// 添加账号
#[tauri::command]
pub async fn add_account(app: tauri::AppHandle, email: String) -> Result<Account, String> {
    let account = modules::official::add_local(&email)?;
    modules::tray::update_tray_menus(&app);
    Ok(account)
}

/// 删除账号
/// 删除账号
#[tauri::command]
pub async fn delete_account(app: tauri::AppHandle, account_id: String) -> Result<(), String> {
    modules::account::delete_account(&account_id)?;
    modules::tray::update_tray_menus(&app);
    Ok(())
}

/// 批量删除账号
#[tauri::command]
pub async fn delete_accounts(
    app: tauri::AppHandle,
    account_ids: Vec<String>,
) -> Result<(), String> {
    modules::logger::log_info(&format!(
        "收到批量删除请求，共 {} 个账号",
        account_ids.len()
    ));
    modules::account::delete_accounts(&account_ids).map_err(|e| {
        modules::logger::log_error(&format!("批量删除失败: {}", e));
        e
    })?;

    // 强制同步托盘
    crate::modules::tray::update_tray_menus(&app);

    Ok(())
}

/// 重新排序账号列表
/// 根据传入的账号ID数组顺序更新账号排列
#[tauri::command]
pub async fn reorder_accounts(account_ids: Vec<String>) -> Result<(), String> {
    modules::logger::log_info(&format!(
        "收到账号重排序请求，共 {} 个账号",
        account_ids.len()
    ));
    modules::account::reorder_accounts(&account_ids).map_err(|e| {
        modules::logger::log_error(&format!("账号重排序失败: {}", e));
        e
    })?;

    Ok(())
}

#[tauri::command]
pub fn manage_chrome_profile(account_id: String, directory: Option<String>) -> Result<modules::chrome_profiles::Choices, String> {
    modules::chrome_profiles::manage(&account_id, directory)
}

#[tauri::command]
pub async fn switch_account(account_id: String, target_ide: Option<String>) -> Result<&'static str, String> {
    modules::official::begin_login(&account_id, target_ide.as_deref())
}

#[tauri::command]
pub async fn query_official_usage(app: tauri::AppHandle) -> Result<modules::official::Usage, String> {
    let usage = modules::official::usage().await?;
    if usage.account_id.is_some() {
        let _ = app.emit("accounts://refreshed", ());
        modules::tray::update_tray_menus(&app);
    }
    Ok(usage)
}

/// 获取当前账号
#[tauri::command]
pub async fn get_current_account(target_ide: Option<String>) -> Result<Option<Account>, String> {
    // println!("🚀 Backend Command: get_current_account called"); // Commented out to reduce noise for frequent calls, relies on frontend log for frequency
    // Actually user WANTS to see it.
    modules::logger::log_info("Backend Command: get_current_account called");

    let account_id = modules::account::get_current_account_id_for_target(target_ide.as_deref())?;

    if let Some(id) = account_id {
        // modules::logger::log_info(&format!("   Found current account ID: {}", id));
        modules::load_account(&id).map(modules::official::public_record).map(Some)
    } else {
        modules::logger::log_info("   No current account set");
        Ok(None)
    }
}

#[tauri::command]
pub async fn resolve_quota_refresh_notice(enable_auto_refresh: bool) -> Result<AppConfig, String> {
    modules::resolve_quota_refresh_notice(enable_auto_refresh)
}

#[tauri::command]
pub async fn load_config() -> Result<AppConfig, String> {
    modules::load_app_config()
}

/// 保存配置
#[tauri::command]
pub async fn save_config(app: tauri::AppHandle, config: AppConfig) -> Result<(), String> {
    // Ordinary saves preserve dedicated desktop preferences under
    // the same configuration lock, including stale snapshots from other windows.
    modules::save_app_config(&config)?;
    crate::utils::http::invalidate_clients();
    let _ = app.emit("config://updated", ());
    Ok(())
}

/// 打开数据目录
#[tauri::command]
pub async fn open_data_folder() -> Result<(), String> {
    let path = modules::account::get_data_dir()?;

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("打开文件夹失败: {}", e))?;
    }

    #[cfg(target_os = "windows")]
    {
        use crate::utils::command::CommandExtWrapper;
        std::process::Command::new("explorer")
            .creation_flags_windows()
            .arg(path)
            .spawn()
            .map_err(|e| format!("打开文件夹失败: {}", e))?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("打开文件夹失败: {}", e))?;
    }

    Ok(())
}

/// 获取数据目录绝对路径
#[tauri::command]
pub async fn get_data_dir_path() -> Result<String, String> {
    let path = modules::account::get_data_dir()?;
    Ok(path.to_string_lossy().to_string())
}

/// 显示主窗口
#[tauri::command]
pub async fn show_main_window(app: tauri::AppHandle) -> Result<(), String> {
    modules::desktop::show_main(&app)
}

/// 设置窗口主题（用于同步 Windows 标题栏按钮颜色）
#[tauri::command]
pub async fn set_window_theme(window: tauri::Window, theme: String) -> Result<(), String> {
    use tauri::Theme;

    let tauri_theme = match theme.as_str() {
        "dark" => Some(Theme::Dark),
        "light" => Some(Theme::Light),
        _ => None, // system default
    };

    window.set_theme(tauri_theme).map_err(|e| e.to_string())
}

/// 更新账号自定义标签
#[tauri::command]
pub async fn update_account_label(account_id: String, label: String) -> Result<(), String> {
    // 验证标签长度（按字符数计算，支持中文）
    if label.chars().count() > 15 {
        return Err("Label must be 15 characters or fewer.".into());
    }

    // Serialize updates with official usage snapshots.
    let _write = modules::account::lock_account_file_updates()?;
    let mut account = modules::account::load_account(&account_id)?;
    account.custom_label = if label.is_empty() { None } else { Some(label.clone()) };
    modules::account::save_account(&account)?;

    Ok(())
}

/// 读取 Antigravity 原生对话数据库中的本地 Token 用量
#[tauri::command]
pub async fn get_local_token_usage(
) -> Result<crate::modules::native_token_stats::LocalTokenUsageSummary, String> {
    let summary = tokio::task::spawn_blocking(crate::modules::native_token_stats::get_local_token_usage)
        .await
        .map_err(|error| format!("读取本地 Token 统计任务失败: {}", error))??;
    crate::modules::menu_bar_usage::remember(&summary);
    Ok(summary)
}

/// Compact local daily usage for the tray, without a network pricing request.
#[tauri::command]
pub async fn get_menu_bar_usage() -> Result<crate::modules::menu_bar_usage::MenuBarUsage, String> {
    crate::modules::menu_bar_usage::load().await
}

/// 同步 Google 官方 API 价格，用于本地费用等价估算
#[tauri::command]
pub async fn get_api_pricing() -> Result<crate::modules::api_pricing::ApiPricingSnapshot, String> {
    crate::modules::api_pricing::get_api_pricing().await
}

/// 检查 GitHub Releases 获取最新版本信息
#[tauri::command]
pub async fn check_for_updates() -> Result<crate::modules::updater::UpdateInfo, String> {
    crate::modules::updater::check_for_updates().await
}

#[tauri::command]
pub fn get_running_version() -> String { env!("CARGO_PKG_VERSION").into() }

#[tauri::command]
pub async fn download_and_install_update(app: tauri::AppHandle, expected_version: String, progress: tauri::ipc::Channel<crate::modules::updater::UpdateProgress>) -> Result<(), String> {
    crate::modules::updater::download_and_install(app, expected_version, progress).await
}

/// 获取实时/缓存汇率
#[tauri::command]
pub async fn get_exchange_rate(config_rate: Option<f64>, auto_fetch: Option<bool>) -> Result<modules::api_pricing::ExchangeRateSnapshot, String> {
    let auto = auto_fetch.unwrap_or(true);
    Ok(modules::api_pricing::get_exchange_rate(config_rate, auto).await)
}

/// 获取所有账号配额价值与等效 Token 折算总览
#[tauri::command]
pub async fn get_account_quota_valuations() -> Result<modules::account_usage::QuotaValuationResponse, String> {
    modules::account_usage::calculate_all_account_valuations().await
}

/// 获取周期配额变化历史流水与汇总统计
#[tauri::command]
pub async fn get_quota_cycle_history(account_id: Option<String>) -> Result<modules::account_usage::QuotaCycleHistoryResponse, String> {
    modules::account_usage::get_quota_cycle_history(account_id).await
}
