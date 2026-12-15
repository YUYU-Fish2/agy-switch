//! Explicit handoff and one read-only query to the installed official runtime.
use super::account;
use crate::models::{
    quota::{QuotaBucket, QuotaGroup},
    Account, QuotaData, TokenData,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf, process::Stdio};
use tokio::io::AsyncReadExt;

const UNAVAILABLE: &str = "official_usage_unavailable";
const INVALID: &str = "official_usage_unknown";
pub(super) const LIMIT: u64 = 256 * 1024;

fn empty_token() -> TokenData {
    TokenData::new(
        String::new(),
        String::new(),
        0,
        None,
        None,
        None,
        false,
        None,
    )
}
pub fn public_record(mut row: Account) -> Account {
    if !row.disabled && !row.validation_blocked {
        if let Ok(root) = crate::cli::data_dir() {
            super::statusline::overlay(&root, &row.id, &row.email, &mut row.quota);
        }
    }
    row.token = empty_token();
    row.device_profile = None;
    row.validation_url = None;
    row.validation_blocked_reason = None;
    row.disabled_reason = None;
    row
}
fn valid_email(email: &str) -> bool {
    email.len() <= 254
        && email.is_ascii()
        && !email.contains(|c: char| c.is_control() || c.is_whitespace())
        && email.split_once('@').is_some_and(|(a, b)| {
            !a.is_empty()
                && !b.contains('@')
                && b.contains('.')
                && !b.starts_with('.')
                && !b.ends_with('.')
        })
}
pub fn add_local(email: &str) -> Result<Account, String> {
    let email = email.trim();
    if !valid_email(email) {
        return Err("invalid_email".into());
    }
    let _guard = crate::cli::SwitchLock::acquire(&account::get_data_dir()?)?;
    account::add_account(email.to_string(), None, empty_token())
        .map_err(|_| "local_add_failed".into())
}

pub fn executable() -> Result<PathBuf, String> {
    #[cfg(windows)]
    let paths = [dirs::data_local_dir()
        .ok_or(UNAVAILABLE)?
        .join(r"agy\bin\agy.exe")];
    #[cfg(not(windows))]
    let paths = {
        let home = dirs::home_dir().ok_or(UNAVAILABLE)?;
        [
            home.join(".local/bin/agy"),
            home.join(".agy/bin/agy"),
            PathBuf::from("/opt/homebrew/bin/agy"),
            PathBuf::from("/usr/local/bin/agy"),
            PathBuf::from("/usr/bin/agy"),
        ]
    };
    paths
        .into_iter()
        .find(|p| p.is_absolute() && p.is_file())
        .ok_or_else(|| UNAVAILABLE.into())
}

pub fn target_email(id: &str) -> Result<String, String> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
    {
        return Err("account_unavailable".into());
    }
    let snapshot = super::account_dashboard::snapshot()?;
    let mut rows = snapshot.accounts.iter().filter(|a| a.id == id);
    let row = rows.next().ok_or("account_unavailable")?;
    if rows.next().is_some()
        || row.read_status != "loaded"
        || row.disabled
        || !valid_email(&row.email)
    {
        return Err("account_unavailable".into());
    }
    Ok(row.email.clone())
}

pub fn begin_login(id: &str, target: Option<&str>) -> Result<&'static str, String> {
    let target = match target.unwrap_or("app") {
        "app" | "app_cli" => "app",
        "agy" => "agy",
        "ide" => "ide",
        _ => return Err("unsupported_target".into()),
    };
    let root = account::get_data_dir()?;
    let _guard = crate::cli::SwitchLock::acquire(&root)?;
    let _email = target_email(id)?;
    // A generation shared with the CLI invalidates reads that straddle this handoff.
    crate::utils::fs::write_atomic(
        root.join("login-generation"),
        uuid::Uuid::new_v4().as_bytes(),
    )
    .map_err(|_| "login_unavailable")?;
    #[cfg(windows)]
    if target != "ide" && super::chrome_profiles::launch(id, &_email, target)? {
        return Ok("chrome_login");
    }
    if target == "agy" {
        return Err("cli_profile_required".into());
    }
    open_client(target)?;
    Ok("client_login")
}

/// Open the official UI without replaying historical command-line arguments.
pub(super) fn open_client(target: &str) -> Result<(), String> {
    let path = super::process::get_antigravity_executable_path(Some(target))
        .filter(|p| p.is_absolute() && p.exists())
        .ok_or("official_client_unavailable")?;
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut c = std::process::Command::new("/usr/bin/open");
        c.arg(path);
        c
    };
    #[cfg(not(target_os = "macos"))]
    let mut command = std::process::Command::new(path);
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "official_client_unavailable")?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[derive(Deserialize)]
struct Response {
    #[serde(default, alias = "account_email")]
    email: Option<String>,
    #[serde(alias = "quotas")]
    quota: BTreeMap<String, Bucket>,
}
#[derive(Deserialize)]
struct UsageGroup {
    buckets: Vec<NamedBucket>,
}
#[derive(Deserialize)]
struct NamedBucket {
    id: String,
    #[serde(flatten)]
    bucket: Bucket,
}
#[derive(Deserialize)]
struct Bucket {
    #[serde(alias = "remainingFraction")]
    remaining_fraction: Option<f64>,
    #[serde(alias = "remainingAmount")]
    remaining_amount: Option<f64>,
    #[serde(alias = "resetTime")]
    reset_time: Option<String>,
    #[serde(default)]
    disabled: bool,
}
#[derive(Clone, Debug, Serialize)]
pub struct Row {
    name: String,
    remaining_fraction: Option<f64>,
    remaining_amount: Option<f64>,
    reset_time: Option<String>,
    disabled: bool,
}
#[derive(Clone, Debug, Serialize)]
pub struct Usage {
    source: &'static str,
    observed_at: i64,
    pub account_id: Option<String>,
    rows: Vec<Row>,
}
impl Usage {
    pub fn summary(&self) -> String {
        let mut text = String::from("agy usage --json");
        for row in &self.rows {
            let value = if row.disabled {
                "disabled".into()
            } else if let Some(f) = row.remaining_fraction {
                format!("{:.1}%", f * 100.0)
            } else {
                row.remaining_amount
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| "?".into())
            };
            text.push_str(&format!(
                "\n{}  {}  {}",
                row.name,
                value,
                row.reset_time.as_deref().unwrap_or("")
            ));
        }
        text
    }
}
fn parse(bytes: &[u8], now: i64) -> Result<(Option<String>, Usage), String> {
    let raw: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| INVALID)?;
    parse_response(raw, now)
}

pub(super) fn parse_response(
    raw: serde_json::Value,
    now: i64,
) -> Result<(Option<String>, Usage), String> {
    if ["error", "api_key", "apiKey"]
        .iter()
        .any(|k| raw.get(*k).is_some_and(|v| !v.is_null()))
        || ["auth_type", "auth_mode", "authType"].iter().any(|k| {
            raw.get(*k)
                .and_then(|v| v.as_str())
                .is_some_and(|s| s.to_ascii_lowercase().contains("api"))
        })
    {
        return Err(INVALID.into());
    }
    if raw.get("status").is_some_and(|status| status != "SUCCESS") {
        return Err(INVALID.into());
    }
    let data = if let Some(groups) = raw.pointer("/command/data/groups") {
        // The CLI's command envelope identifies a session, not a signed-in account.
        // Only read quota buckets. Never infer identity from the response text.
        if raw["status"] != "SUCCESS" || raw.get("quota").is_some() || raw.get("quotas").is_some() {
            return Err(INVALID.into());
        }
        let groups = Vec::<UsageGroup>::deserialize(groups).map_err(|_| INVALID)?;
        let mut quota = BTreeMap::new();
        for entry in groups.into_iter().flat_map(|g| g.buckets) {
            if quota.insert(entry.id, entry.bucket).is_some() {
                return Err(INVALID.into());
            }
        }
        Response { email: None, quota }
    } else {
        serde_json::from_value(raw).map_err(|_| INVALID)?
    };
    if data.quota.is_empty() || data.quota.len() > 100 {
        return Err(INVALID.into());
    }
    let mut rows = vec![];
    for (name, b) in data.quota {
        if name.is_empty()
            || name.len() > 80
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_- .".contains(&c))
        {
            return Err(INVALID.into());
        }
        let reset = b
            .reset_time
            .as_deref()
            .map(chrono::DateTime::parse_from_rfc3339)
            .transpose()
            .map_err(|_| INVALID)?;
        let usable = !b.disabled && !reset.as_ref().is_some_and(|t| t.timestamp() <= now);
        rows.push(Row {
            name,
            disabled: b.disabled,
            remaining_fraction: b
                .remaining_fraction
                .filter(|f| usable && (0.0..=1.0).contains(f)),
            remaining_amount: b.remaining_amount.filter(|n| usable && *n >= 0.0),
            reset_time: reset.map(|t| t.to_rfc3339()),
        });
    }
    if !rows.iter().any(|r| {
        r.disabled
            || r.remaining_fraction.is_some()
            || r.remaining_amount.is_some()
            || r.reset_time.is_some()
    }) {
        return Err(INVALID.into());
    }
    Ok((
        data.email.filter(|s| valid_email(s)),
        Usage {
            source: "agy usage --json",
            observed_at: now,
            account_id: None,
            rows,
        },
    ))
}

// Only known windows with a reset time can be represented in the account cache.
pub(super) fn snapshot(usage: &Usage) -> Option<QuotaData> {
    let mut groups: BTreeMap<String, Vec<QuotaBucket>> = BTreeMap::new();
    for r in &usage.rows {
        let Some((pool, window @ ("weekly" | "5h"))) = r.name.rsplit_once('-') else {
            continue;
        };
        let (Some(f), Some(reset)) = (r.remaining_fraction, &r.reset_time) else {
            continue;
        };
        let name = match pool {
            "gemini" => "Gemini",
            "3p" => "Claude / GPT",
            "gemini-argon-wtu" => "Gemini 4 Argon",
            "gemini-carbon-wtu" | "gemini-carbon" => "Gemini 4 Carbon",
            _ => continue,
        };
        groups.entry(name.into()).or_default().push(QuotaBucket {
            bucket_id: r.name.clone(),
            window: window.into(),
            remaining_fraction: f,
            remaining_fraction_known: Some(true),
            reset_time: reset.clone(),
            display_name: None,
            description: None,
        });
    }
    if groups.is_empty() {
        return None;
    }
    let mut q = QuotaData::new();
    q.last_updated = usage.observed_at;
    q.quota_groups = Some(
        groups
            .into_iter()
            .map(|(display_name, buckets)| QuotaGroup {
                display_name,
                description: None,
                buckets,
            })
            .collect(),
    );
    Some(q)
}
async fn read_cli(args: [&str; 2], limit: u64) -> Result<Vec<u8>, String> {
    let exe = executable()?;
    let mut cmd = tokio::process::Command::new(&exe);
    cmd.current_dir(exe.parent().ok_or(UNAVAILABLE)?);
    cmd.args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(0x08000000);
    let mut child = cmd.spawn().map_err(|_| UNAVAILABLE)?;
    let mut bytes = Vec::new();
    child
        .stdout
        .take()
        .ok_or(UNAVAILABLE)?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| UNAVAILABLE)?;
    if bytes.len() as u64 > limit || !child.wait().await.map_err(|_| UNAVAILABLE)?.success() {
        return Err(UNAVAILABLE.into());
    }
    Ok(bytes)
}

// Only the explicit identity line from the official CLI is evidence. Never
// extract an address from diagnostics, a login hint, or a conversation.
fn signed_in_email(bytes: &[u8]) -> Option<String> {
    let line = std::str::from_utf8(bytes).ok()?.trim();
    let email = line
        .strip_prefix("Signed in as ")?
        .strip_suffix(" (Google OAuth).")?;
    valid_email(email).then(|| email.to_ascii_lowercase())
}

async fn cli_identity() -> Option<String> {
    let bytes = tokio::time::timeout(
        std::time::Duration::from_secs(3),
        read_cli(["login", "--status"], 4096),
    )
    .await
    .ok()?
    .ok()?;
    signed_in_email(&bytes)
}
fn generation(root: &std::path::Path) -> Result<Vec<u8>, String> {
    match std::fs::read(root.join("login-generation")) {
        Ok(bytes) => Ok(bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(_) => Err(UNAVAILABLE.into()),
    }
}
async fn query() -> Result<Usage, String> {
    query_with_identity(
        &account::get_data_dir()?,
        read_cli(["usage", "--json"], LIMIT),
        std::time::Duration::from_secs(15),
        cli_identity,
    )
    .await
}

async fn query_with_identity<F: std::future::Future<Output = Option<String>>>(
    root: &std::path::Path,
    output: impl std::future::Future<Output = Result<Vec<u8>, String>>,
    timeout: std::time::Duration,
    mut identity: impl FnMut() -> F,
) -> Result<Usage, String> {
    let before = {
        let _guard = crate::cli::SwitchLock::acquire(root)?;
        generation(root)?
    };
    let initial = identity().await;
    if generation(root)? != before {
        return Err("official_usage_stale".into());
    }
    let bytes = tokio::time::timeout(timeout, output)
        .await
        .map_err(|_| UNAVAILABLE)??;
    if bytes.len() as u64 > LIMIT {
        return Err(INVALID.into());
    }
    let (reported, mut usage) = parse(&bytes, chrono::Utc::now().timestamp())?;
    let email = if let Some(initial) = initial {
        if reported
            .as_ref()
            .is_some_and(|e| !initial.eq_ignore_ascii_case(e))
        {
            return Err("official_usage_stale".into());
        }
        match identity().await {
            Some(end) if initial.eq_ignore_ascii_case(&end) => Some(initial),
            Some(_) => return Err("official_usage_stale".into()),
            None => None,
        }
    } else {
        reported
    };
    let _guard = crate::cli::SwitchLock::acquire(root)?;
    if generation(root)? != before {
        return Err("official_usage_stale".into());
    }
    let (Some(email), Some(quota)) = (email, snapshot(&usage)) else {
        return Ok(usage);
    };
    let _write = account::lock_account_file_updates()?;
    let Ok(index) = super::account_dashboard::snapshot_in_dir(root) else {
        return Ok(usage);
    };
    let mut found = index
        .accounts
        .iter()
        .filter(|a| a.email.eq_ignore_ascii_case(&email));
    let (Some(row), None) = (found.next(), found.next()) else {
        return Ok(usage);
    };
    if row.disabled
        || row.validation_blocked
        || row.quota.as_ref().is_some_and(|q| q.is_forbidden)
        || row.read_status != "loaded"
        || index
            .accounts
            .iter()
            .filter(|other| other.id == row.id)
            .count()
            != 1
    {
        return Ok(usage);
    }
    let path = root.join("accounts").join(format!("{}.json", row.id));
    if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return Ok(usage);
    }
    // Patch only the quota field. Preserve legacy and newer account metadata.
    let mut latest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).map_err(|_| UNAVAILABLE)?)
            .map_err(|_| INVALID)?;
    if latest["id"].as_str() == Some(row.id.as_str())
        && latest["email"]
            .as_str()
            .is_some_and(|s| s.eq_ignore_ascii_case(&email))
        && latest["disabled"].as_bool() != Some(true)
        && !latest["quota"]["last_updated"]
            .as_i64()
            .is_some_and(|t| t >= usage.observed_at)
    {
        // Preserve the plan, forwarding rules and other non-observation metadata.
        // Old model readings cannot share the new grouped observation's timestamp.
        let mut fresh = serde_json::to_value(quota).map_err(|_| INVALID)?;
        if latest["quota"].is_object() {
            for key in ["models", "quota_groups", "last_updated"] {
                latest["quota"][key] = fresh[key].take();
            }
        } else {
            latest["quota"] = fresh;
        }
        crate::utils::fs::write_atomic(
            path,
            &serde_json::to_vec_pretty(&latest).map_err(|_| INVALID)?,
        )
        .map_err(|_| UNAVAILABLE)?;
        usage.account_id = Some(row.id.clone());
    }
    Ok(usage)
}

pub async fn usage() -> Result<Usage, String> {
    static REQUEST: super::quota_refresh::SingleFlight<Usage> =
        super::quota_refresh::SingleFlight::new();
    REQUEST.run(query).await
}

#[cfg(test)]
mod tests {
    use super::*;
    async fn query_at(
        root: &std::path::Path,
        output: impl std::future::Future<Output = Result<Vec<u8>, String>>,
        timeout: std::time::Duration,
    ) -> Result<Usage, String> {
        query_with_identity(root, output, timeout, || async { None }).await
    }

    #[test]
    fn status_requires_an_unambiguous_google_identity() {
        assert_eq!(
            signed_in_email(b"Signed in as B@example.invalid (Google OAuth).\r\n").as_deref(),
            Some("b@example.invalid")
        );
        for line in ["", "Sign in as b@example.invalid", "Signed in as B@example.invalid (API key).",
            "Signed in as B@example.invalid (Google OAuth).\nSigned in as A@example.invalid (Google OAuth)."] {
            assert_eq!(signed_in_email(line.as_bytes()), None);
        }
    }
    #[tokio::test]
    async fn grouped_usage_is_displayed_without_guessing_the_account() {
        let dir = tempfile::tempdir().unwrap();
        let payload = serde_json::json!({
            "status": "SUCCESS", "conversation_id": "fixture-sensitive",
            "response": "fixture-sensitive", "usage": {"total_tokens": 10},
            "command": {"name": "usage", "data": {"groups": [
                {"name": "Gemini", "buckets": [
                    {"id": "gemini-5h", "name": "5 hours", "window": "5h",
                     "remaining_fraction": 0, "reset_time": "2099-01-01T00:00:00Z"},
                    {"id": "gemini-weekly", "window": "weekly", "remaining_fraction": 0.75}
                ]},
                {"name": "Other", "buckets": [
                    {"id": "credits", "remaining_amount": 4},
                    {"id": "3p-5h", "remaining_fraction": 1, "reset_time": "1970-01-01T00:00:00Z"}
                ]}
            ]}}
        });
        let usage = query_at(
            dir.path(),
            async { Ok(payload.to_string().into_bytes()) },
            std::time::Duration::from_secs(1),
        )
        .await
        .unwrap();
        assert!(usage.account_id.is_none());
        assert!(!dir.path().join("accounts.json").exists());
        assert!(!serde_json::to_string(&usage)
            .unwrap()
            .contains("fixture-sensitive"));
        assert_eq!(usage.rows.len(), 4);
        let row = |id: &str| usage.rows.iter().find(|r| r.name == id).unwrap();
        assert_eq!(row("gemini-5h").remaining_fraction, Some(0.0));
        assert_eq!(row("gemini-weekly").remaining_fraction, Some(0.75));
        assert_eq!(row("credits").remaining_amount, Some(4.0));
        assert_eq!(row("3p-5h").remaining_fraction, None);
    }

    #[test]
    fn failed_or_ambiguous_usage_responses_are_rejected() {
        for bytes in [
            r#"{"status":"ERROR","quota":{"gemini-5h":{"remaining_fraction":1}}}"#,
            r#"{"status":"SUCCESS","command":{"data":{"groups":[]}}}"#,
            r#"{"status":"SUCCESS","quota":{"x":{"remaining_fraction":1}},"command":{"data":{"groups":[]}}}"#,
            r#"{"status":"SUCCESS","command":{"data":{"groups":[{"buckets":[{"id":"a","remaining_fraction":0},{"id":"a","remaining_fraction":1}]}]}}}"#,
        ] {
            assert!(parse(bytes.as_bytes(), 1).is_err());
        }
    }

    #[test]
    fn anonymous_zero_is_known_and_amounts_are_not_fractions() {
        let (email, u) = parse(br#"{"quota":{"gemini-5h":{"remaining_fraction":0,"reset_time":"2030-01-01T00:00:00Z"},"credits":{"remaining_amount":7}},"token":"secret"}"#, 1).unwrap();
        assert!(email.is_none());
        assert_eq!(
            snapshot(&u).unwrap().quota_groups.unwrap()[0].buckets[0].remaining_fraction_known,
            Some(true)
        );
        assert!(!serde_json::to_string(&u).unwrap().contains("secret"));
        assert_eq!(u.rows[0].remaining_fraction, None);
    }
    #[test]
    fn expired_disabled_and_unknown_are_not_fresh() {
        let (_, u) = parse(br#"{"quota":{"gemini-5h":{"remaining_fraction":1,"reset_time":"2020-01-01T00:00:00Z"},"3p-weekly":{"remaining_fraction":1,"disabled":true}}}"#, 2000000000).unwrap();
        assert!(snapshot(&u).is_none());
        assert!(parse(br#"{"quota":{"x":{"remaining_fraction":2}}}"#, 1).is_err());
        assert!(parse(
            br#"{"auth_type":"api_key","quota":{"x":{"remaining_fraction":0.9}}}"#,
            1
        )
        .is_err());
        assert!(parse(b"unknown", 1).is_err());
    }

    #[tokio::test]
    async fn stable_cli_identity_updates_only_its_own_grouped_quota() {
        use serde_json::json;
        use std::{fs, time::Duration};
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let row = json!({"id":"B","email":"b@example.invalid","last_used":1,"created_at":1,
            "quota":{"models":[],"last_updated":1,"subscription_tier":"PRO",
            "model_forwarding_rules":{"old":"new"}}});
        let index = json!({"version":"2.0","current_account_id":"A","accounts":[row.clone()]});
        fs::create_dir(root.join("accounts")).unwrap();
        fs::write(root.join("accounts.json"), index.to_string()).unwrap();
        let path = root.join("accounts/B.json");
        fs::write(&path, row.to_string()).unwrap();
        let grouped =
            || async {
                Ok(json!({"status":"SUCCESS","command":{"data":{"groups":[{"buckets":[
                {"id":"gemini-5h","remaining_fraction":0,"reset_time":"2099-01-01T00:00:00Z"},
                {"id":"3p-weekly","remaining_fraction":0.75,"reset_time":"2099-01-02T00:00:00Z"}
            ]}]}}}).to_string().into_bytes())
            };
        let timeout = Duration::from_secs(1);
        let mut changed = ["b@example.invalid", "a@example.invalid"].into_iter();
        assert_eq!(
            query_with_identity(root, grouped(), timeout, || std::future::ready(
                changed.next().map(String::from)
            ))
            .await
            .unwrap_err(),
            "official_usage_stale"
        );
        let mut lost = Some("b@example.invalid".to_string());
        assert!(
            query_with_identity(root, grouped(), timeout, || std::future::ready(lost.take()))
                .await
                .unwrap()
                .account_id
                .is_none()
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), row.to_string());
        let result = query_with_identity(root, grouped(), timeout, || async {
            signed_in_email(b"Signed in as B@example.invalid (Google OAuth).\n")
        })
        .await
        .unwrap();
        assert_eq!(result.account_id.as_deref(), Some("B"));
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["quota"]["model_forwarding_rules"]["old"], "new");
        let view = super::super::account_dashboard::snapshot_in_dir(root).unwrap();
        let quota = view.accounts[0].quota.as_ref().unwrap();
        assert_eq!(quota.subscription_tier.as_deref(), Some("PRO"));
        let groups = quota.groups.as_ref().unwrap();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].buckets[0].remaining_fraction, Some(0.75));
        assert_eq!(groups[1].buckets[0].remaining_fraction, Some(0.0));
        assert_eq!(
            fs::read_to_string(root.join("accounts.json")).unwrap(),
            index.to_string()
        );
    }

    #[tokio::test]
    async fn cli_result_never_selects_an_account_or_overwrites_an_ambiguous_match() {
        use serde_json::json;
        use std::{fs, time::Duration};
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let path = root.join("accounts/B.json");
        fs::create_dir(root.join("accounts")).unwrap();
        let row = json!({"id":"B","email":"b@example.invalid","created_at":1,"last_used":1,"extra":"retained"});
        let mut index =
            json!({"version":"2.0","current_account_id":"A","accounts":[row.clone(),row.clone()]});
        fs::write(&path, row.to_string()).unwrap();
        fs::write(root.join("accounts.json"), index.to_string()).unwrap();
        let fake = || async {
            Ok(json!({"email":"B@example.invalid","quota":{"gemini-5h":{"remaining_fraction":0.5,"reset_time":"2099-01-01T00:00:00Z"}}}).to_string().into_bytes())
        };
        let timeout = Duration::from_secs(1);
        assert!(query_at(root, fake(), timeout)
            .await
            .unwrap()
            .account_id
            .is_none());
        assert_eq!(fs::read_to_string(&path).unwrap(), row.to_string());
        index["accounts"] = json!([row.clone()]);
        fs::write(root.join("accounts.json"), index.to_string()).unwrap();
        let late = async {
            fs::write(root.join("login-generation"), b"changed").unwrap();
            fake().await
        };
        assert_eq!(
            query_at(root, late, timeout).await.unwrap_err(),
            "official_usage_stale"
        );
        assert!(
            query_at(root, std::future::pending(), Duration::from_millis(5))
                .await
                .is_err()
        );
        assert!(
            query_at(root, async { Ok(vec![b'x'; LIMIT as usize + 1]) }, timeout)
                .await
                .is_err()
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), row.to_string());
        assert_eq!(
            query_at(root, fake(), timeout)
                .await
                .unwrap()
                .account_id
                .as_deref(),
            Some("B")
        );
        assert_eq!(
            fs::read_to_string(root.join("accounts.json")).unwrap(),
            index.to_string()
        );
        let updated: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(updated["extra"], "retained");
        assert_eq!(
            updated["quota"]["quota_groups"][0]["buckets"][0]["remaining_fraction"],
            0.5
        );
    }

    #[test]
    fn webview_cannot_obtain_original_secrets() {
        let mut row = Account::new("A".into(), "a@example.invalid".into(), empty_token());
        row.token.access_token = "fixture-sensitive".into();
        row.token.refresh_token = "fixture-sensitive".into();
        row.validation_url = Some("fixture-sensitive".into());
        assert!(!serde_json::to_string(&public_record(row.clone()))
            .unwrap()
            .contains("fixture-sensitive"));
        assert_eq!(row.token.refresh_token, "fixture-sensitive");
    }
}
