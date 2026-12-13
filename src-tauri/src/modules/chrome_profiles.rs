//! Chrome's Local State is used only for profile names and primary email matches.
//! No cookies, login database, password store, remote debugging or shell.
use serde::Serialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
const INVALID: &str = "chrome_profile_invalid";
const MISSING: &str = "chrome_login_unavailable";
#[derive(Serialize)]
pub struct Choice {
    directory: String,
    name: String,
    matches: bool,
}
#[derive(Serialize)]
pub struct Choices {
    profiles: Vec<Choice>,
    selected: Option<String>,
}
fn valid(s: &str) -> bool {
    s == "Default"
        || s.strip_prefix("Profile ").is_some_and(|n| {
            !n.is_empty()
                && n.len() <= 9
                && !n.starts_with('0')
                && n.bytes().all(|b| b.is_ascii_digit())
        })
}
fn bindings(path: &Path) -> Result<BTreeMap<String, String>, String> {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| INVALID.into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(_) => Err(INVALID.into()),
    }
}
fn list(root: &Path, email: &str) -> Result<Vec<Choice>, String> {
    let file = root.join("Local State");
    if !file.exists() {
        return Ok(vec![]);
    }
    let json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(file).map_err(|_| INVALID)?).map_err(|_| INVALID)?;
    let entries = json
        .pointer("/profile/info_cache")
        .and_then(|v| v.as_object())
        .ok_or(INVALID)?;
    let mut profiles = vec![];
    for (dir, meta) in entries {
        if !valid(dir) || !root.join(dir).is_dir() {
            continue;
        }
        let username = meta["user_name"].as_str().unwrap_or("").trim();
        if !username.is_empty() && !username.eq_ignore_ascii_case(email) {
            continue;
        }
        profiles.push(Choice {
            directory: dir.clone(),
            name: meta["name"]
                .as_str()
                .unwrap_or(dir)
                .chars()
                .filter(|c| !c.is_control())
                .take(100)
                .collect(),
            matches: !username.is_empty(),
        });
    }
    Ok(profiles)
}
fn chrome_root() -> Result<PathBuf, String> {
    if !cfg!(windows) {
        return Err(MISSING.into());
    }
    Ok(dirs::data_local_dir()
        .ok_or(MISSING)?
        .join(r"Google\Chrome\User Data"))
}
fn choose(choices: &Choices) -> Result<Option<&str>, String> {
    if let Some(dir) = choices.selected.as_deref() {
        if choices.profiles.iter().any(|p| p.directory == dir) {
            return Ok(Some(dir));
        }
        return Err(INVALID.into());
    }
    let mut matches = choices.profiles.iter().filter(|p| p.matches);
    match (matches.next(), matches.next()) {
        (Some(p), None) => Ok(Some(&p.directory)),
        (None, _) => Ok(None),
        _ => Err("chrome_profile_ambiguous".into()),
    }
}
fn choices(id: &str, email: &str, change: Option<String>) -> Result<Choices, String> {
    let path = super::account::get_data_dir()?.join("chrome-profiles.json");
    let mut map = bindings(&path)?;
    let profiles = list(&chrome_root()?, email)?;
    if let Some(dir) = change {
        if dir.is_empty() {
            map.remove(id);
        } else if profiles.iter().any(|p| p.directory == dir) {
            map.insert(id.into(), dir);
        } else {
            return Err(INVALID.into());
        }
        crate::utils::fs::write_atomic(path, &serde_json::to_vec(&map).map_err(|_| INVALID)?)
            .map_err(|_| INVALID)?;
    }
    Ok(Choices {
        profiles,
        selected: map.remove(id),
    })
}
pub fn manage(id: &str, change: Option<String>) -> Result<Choices, String> {
    let _guard = crate::cli::SwitchLock::acquire(&super::account::get_data_dir()?)?;
    choices(id, &super::official::target_email(id)?, change)
}
fn chrome() -> Result<PathBuf, String> {
    [
        std::env::var_os("ProgramFiles").map(PathBuf::from),
        std::env::var_os("ProgramFiles(x86)").map(PathBuf::from),
        dirs::data_local_dir(),
    ]
    .into_iter()
    .flatten()
    .map(|root| root.join(r"Google\Chrome\Application\chrome.exe"))
    .find(|p| p.is_absolute() && p.is_file())
    .ok_or_else(|| MISSING.into())
}
fn auth_url(line: &str) -> Option<url::Url> {
    let start = line.find("https://accounts.google.com/")?;
    let url = url::Url::parse(
        line[start..]
            .split(|c: char| c.is_whitespace() || c == '\x1b')
            .next()?,
    )
    .ok()?;
    (url.scheme() == "https"
        && url.host_str() == Some("accounts.google.com")
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
        && matches!(url.path(), "/o/oauth2/v2/auth" | "/o/oauth2/auth")
        && ["client_id", "redirect_uri", "response_type"]
            .iter()
            .all(|key| url.query_pairs().any(|(k, v)| k == *key && !v.is_empty())))
    .then_some(url)
}

#[cfg(windows)]
pub fn launch(id: &str, email: &str, target: &str) -> Result<bool, String> {
    use std::os::windows::process::CommandExt;
    if choose(&choices(id, email, None)?)?.is_none() {
        return Ok(false);
    }
    chrome()?;
    super::official::executable()?;
    // Both desktop and terminal entry points use the same executable they are
    // already running. The child owns its console, so stdin goes straight to agy.
    let mut child = Command::new(std::env::current_exe().map_err(|_| MISSING)?)
        .args(["--official-session", id, target])
        .creation_flags(0x00000010)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| MISSING)?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(true)
}
#[cfg(windows)]
pub fn console(id: &str, open_app: bool) -> i32 {
    use std::io::Write;
    #[link(name = "kernel32")]
    extern "system" {
        fn AllocConsole() -> i32;
        fn SetConsoleOutputCP(code: u32) -> i32;
    }
    unsafe {
        AllocConsole();
        SetConsoleOutputCP(65001);
    }
    let Ok(mut out) = std::fs::OpenOptions::new().write(true).open("CONOUT$") else {
        return 1;
    };
    let result = sign_in(id, &mut out);
    if result.is_ok() && open_app {
        let _ = super::official::open_client("app");
    }
    let _ = writeln!(
        out,
        "{}",
        if result.is_ok() {
            "官方流程已结束，请在 Antigravity 核对账号。 / Verify the account in Antigravity."
        } else {
            "登录未确认。请检查官方 agy 和 Chrome。 / Sign-in unconfirmed. Check agy and Chrome."
        }
    );
    std::thread::sleep(std::time::Duration::from_secs(4));
    i32::from(result.is_err())
}
#[cfg(windows)]
fn sign_in(id: &str, out: &mut std::fs::File) -> Result<(), String> {
    use std::io::{BufRead, BufReader, Read, Write};
    let root = super::account::get_data_dir()?;
    let mut guard = None;
    for _ in 0..30 {
        guard = crate::cli::SwitchLock::acquire(&root).ok();
        if guard.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let _guard = guard.ok_or(MISSING)?;
    let email = super::official::target_email(id)?;
    let profiles = choices(id, &email, None)?;
    let dir = choose(&profiles)?.ok_or(INVALID)?;
    let chrome = chrome()?;
    writeln!(out, "{} / {}\n请核对账号。如获得授权码，仅在此输入并回车。关闭可取消。\nVerify the account. Enter any authorization code here for agy. Close to cancel.", email, dir).map_err(|_| MISSING)?;
    let (read, write) = std::io::pipe().map_err(|_| MISSING)?;
    let exe = super::official::executable()?;
    let mut cli = Command::new(&exe)
        .args(["login", "--no-browser"])
        .current_dir(exe.parent().ok_or(MISSING)?)
        .env("NO_COLOR", "1")
        .stdin(std::fs::File::open("CONIN$").map_err(|_| MISSING)?)
        .stdout(write.try_clone().map_err(|_| MISSING)?)
        .stderr(write)
        .spawn()
        .map_err(|_| MISSING)?;
    // Some agy versions write the URL to stderr. Consume both streams without
    // forwarding their contents to the webview, terminal or logs.
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut reader = BufReader::new(read.take(128 * 1024));
        let mut line = String::new();
        loop {
            line.clear();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                break;
            }
            if let Some(url) = auth_url(&line) {
                let _ = tx.send(url);
                let _ = std::io::copy(&mut reader, &mut std::io::sink());
                break;
            }
        }
    });
    let opened = rx
        .recv_timeout(std::time::Duration::from_secs(45))
        .ok()
        .is_some_and(|url| {
            if !choices(id, &email, None).is_ok_and(|c| choose(&c).ok().flatten() == Some(dir)) {
                return false;
            }
            Command::new(&chrome)
                .arg(format!("--profile-directory={dir}"))
                .arg(url.as_str())
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .is_ok()
        });
    if !opened {
        let _ = cli.kill();
    }
    if cli.wait().map_err(|_| MISSING)?.success() && opened {
        Ok(())
    } else {
        Err(MISSING.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unique_match_conflicts_and_removed_profiles() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        for d in ["Default", "Profile 1", "Profile 2"] {
            std::fs::create_dir(root.join(d)).unwrap();
        }
        std::fs::write(root.join("Local State"),r#"{"profile":{"info_cache":{"Default":{"user_name":"A@test.invalid"},"Profile 1":{"user_name":"B@test.invalid"},"Profile 2":{},"../bad":{}}}}"#).unwrap();
        let mut c = Choices {
            profiles: list(root, "a@test.invalid").unwrap(),
            selected: None,
        };
        assert_eq!(c.profiles.len(), 2);
        assert_eq!(choose(&c).unwrap(), Some("Default"));
        c.profiles[1].matches = true;
        assert!(choose(&c).is_err());
        c.selected = Some("Profile 2".into());
        assert_eq!(choose(&c).unwrap(), Some("Profile 2"));
        c.selected = Some("Profile 1".into());
        assert!(choose(&c).is_err());
        assert!(!valid("Profile 00"));
    }
    #[test]
    fn only_official_oauth_urls() {
        let url = "https://accounts.google.com/o/oauth2/v2/auth?client_id=test&response_type=code&redirect_uri=http%3A%2F%2Flocalhost";
        assert!(auth_url(url).is_some());
        assert!(auth_url(&url.replace(".com/", ".com.example/")).is_none());
        assert!(auth_url("https://accounts.google.com/other").is_none());
    }
}
