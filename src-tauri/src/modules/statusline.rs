//! Local-only input from the official CLI. Never launch a client, read an
//! account file, or pass the original JSON through to the UI or a log.
use super::official::{parse_response, snapshot, LIMIT};
use crate::models::{quota::QuotaGroup, AccountIndex, QuotaData};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use ring::digest::{digest, SHA256};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
struct Observation {
    last_updated: i64,
    quota_groups: Vec<QuotaGroup>,
}

// Binding the cache to both identifiers prevents an index mismatch or reused
// account ID from exposing a different user's observations.
fn path(root: &Path, id: &str, email: &str) -> PathBuf {
    let key = format!("{}\0{}", id, email.to_ascii_lowercase());
    let hash = URL_SAFE_NO_PAD.encode(digest(&SHA256, key.as_bytes()));
    root.join(format!("statusline-{hash}.json"))
}

fn read(file: &Path, now: i64) -> Option<Observation> {
    let meta = file.symlink_metadata().ok()?;
    if !meta.is_file() || meta.len() > LIMIT {
        return None;
    }
    let mut cached: Observation = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
    let groups = &mut cached.quota_groups;
    for group in groups.iter_mut() {
        group.buckets.retain(|b| {
            b.remaining_fraction_known == Some(true)
                && (0.0..=1.0).contains(&b.remaining_fraction)
                && chrono::DateTime::parse_from_rfc3339(&b.reset_time)
                    .is_ok_and(|t| t.timestamp() > now)
        });
    }
    groups.retain(|group| !group.buckets.is_empty());
    Some(cached)
}

pub(crate) fn forget(root: &Path, id: &str, email: &str) {
    let _ = fs::remove_file(path(root, id, email));
}

pub(crate) fn receive(root: &Path, input: impl Read) -> Option<()> {
    let now = chrono::Utc::now().timestamp();
    let mut bytes = Vec::new();
    input.take(LIMIT + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > LIMIT || !root.is_absolute() {
        return None;
    }
    let raw: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    if raw["product"] != "antigravity"
        || !raw["email"].is_string()
        || !raw["quota"].is_object()
        || !matches!(
            raw["agent_state"].as_str(),
            Some("idle" | "working" | "tool_use" | "reviewing")
        )
    {
        return None;
    }
    let (email, usage) = parse_response(raw, now).ok()?;
    let email = email?;
    let quota_groups = snapshot(&usage)?.quota_groups?;
    let index_path = root.join("accounts.json");
    if !index_path.symlink_metadata().ok()?.is_file() {
        return None;
    }
    let index: AccountIndex = serde_json::from_slice(&fs::read(index_path).ok()?).ok()?;
    let mut matches = index
        .accounts
        .iter()
        .filter(|row| row.email.eq_ignore_ascii_case(&email));
    let row = matches.next()?;
    if matches.next().is_some()
        || row.disabled
        || row.id.is_empty()
        || index.accounts.iter().filter(|a| a.id == row.id).count() != 1
    {
        return None;
    }
    let file = path(root, &row.id, &email);
    // The CLI sends a callback on unrelated UI changes too. Replaying the
    // same quota must not make stale readings fresh or churn the disk.
    if let Some(previous) = read(&file, now) {
        if previous.last_updated > now
            || serde_json::to_value(&previous.quota_groups).ok()?
                == serde_json::to_value(&quota_groups).ok()?
        {
            return None;
        }
    }
    let data = serde_json::to_vec(&Observation {
        last_updated: now,
        quota_groups,
    })
    .ok()?;
    crate::utils::fs::write_atomic(file, &data).ok()
}

pub(crate) fn latest(root: &Path, id: &str, email: &str, since: i64) -> Option<QuotaData> {
    let now = chrono::Utc::now().timestamp();
    let cached = read(&path(root, id, email), now)?;
    if cached.last_updated <= since || cached.last_updated > now {
        return None;
    }
    let groups = cached.quota_groups;
    if groups.is_empty() {
        return None;
    }
    let mut quota = QuotaData::new();
    quota.last_updated = cached.last_updated;
    quota.quota_groups = Some(groups);
    Some(quota)
}

pub(crate) fn overlay(root: &Path, id: &str, email: &str, quota: &mut Option<QuotaData>) {
    let prior = quota.as_ref();
    if prior.is_some_and(|q| q.is_forbidden) {
        return;
    }
    if let Some(mut current) = latest(root, id, email, prior.map_or(0, |q| q.last_updated)) {
        if let Some(old) = quota.take() {
            current.subscription_tier = old.subscription_tier;
            current.model_forwarding_rules = old.model_forwarding_rules;
        }
        *quota = Some(current);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn passive_quota_is_bound_to_the_same_account_and_never_overrides_newer_manual_data() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let email = "b@example.invalid";
        let mut account = json!({"id":"B","email":email,"created_at":1,"last_used":1,
            "quota":{"models":[],"last_updated":1,"subscription_tier":"PRO"}});
        let index = json!({"version":"2.0","current_account_id":"A","accounts":[&account]});
        fs::write(root.join("accounts.json"), index.to_string()).unwrap();
        fs::create_dir(root.join("accounts")).unwrap();
        let file = root.join("accounts/B.json");
        fs::write(&file, account.to_string()).unwrap();
        let event = json!({"product":"antigravity","email":email,"agent_state":"working",
            "quota":{"gemini-5h":{"remaining_fraction":0,"reset_time":"2099-01-01T00:00:00Z"}}});
        receive(root, event.to_string().as_bytes()).unwrap();
        let view = || crate::modules::account_dashboard::snapshot_in_dir(root).unwrap();
        let dashboard = view();
        assert_eq!(dashboard.current_account_id.as_deref(), Some("A"));
        let quota = dashboard.accounts[0].quota.as_ref().unwrap();
        assert_eq!(quota.subscription_tier.as_deref(), Some("PRO"));
        assert_eq!(
            quota.groups.as_ref().unwrap()[0].buckets[0].remaining_fraction,
            Some(0.0)
        );
        assert!(latest(root, "B", "different@example.invalid", 0).is_none());
        assert!(latest(root, "A", email, 0).is_none());
        assert!(latest(root, "B", email, quota.last_updated).is_none());
        for flag in ["disabled", "validation_blocked"] {
            account[flag] = json!(true);
            fs::write(&file, account.to_string()).unwrap();
            assert_eq!(view().accounts[0].quota.as_ref().unwrap().last_updated, 1);
            account[flag] = json!(false);
        }
        account["quota"]["is_forbidden"] = json!(true);
        fs::write(&file, account.to_string()).unwrap();
        assert!(view().accounts[0].quota.as_ref().unwrap().is_forbidden);
        forget(root, "B", email);
        assert!(latest(root, "B", email, 0).is_none());
    }
}
