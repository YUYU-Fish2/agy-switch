//! Terminal workflows use the same setting/order operations as one-line commands.
use super::{experiments, output::{terminal_text, Snapshot}, picker::{self, KeyAction, Lang, RawTerminal}, settings, CliError};
use std::{io::{self, Write}, path::Path};

fn text<'a>(lang: Lang, zh: &'a str, en: &'a str) -> &'a str { if lang == Lang::Zh { zh } else { en } }
fn menu(lang: Lang, title: &str, items: &[String], initial: usize) -> Option<usize> {
    picker::select_menu_interactive(title, &items.iter().map(String::as_str).collect::<Vec<_>>(), initial, lang)
}
fn report(lang: Lang, result: Result<(), CliError>) {
    match result {
        Ok(()) => println!("{}", text(lang, "设置已保存。", "Settings saved.")),
        Err(e) => println!("{}", if lang == Lang::En { e.message } else { match e.code {
            2 => "设置无效：保留额度需为 1–98%，候选最低额度需高于保留额度；启用前请选择候选账号。",
            3 => "账号已不存在，请重新加载账号列表。",
            5 => "设置已被其他端修改，或正在切换账号。请重新加载后再试。",
            _ => "无法读取或保存设置，请检查文件权限并重新加载。",
        } }),
    }
    picker::wait_for_key(lang);
}

pub(super) fn show_settings(root: &Path, lang: Lang) {
    loop {
        print!("\x1b[2J\x1b[H");
        let items = [text(lang, "1. 登录方式", "1. Sign-in mode"), text(lang, "2. 账号列表顺序", "2. Account list order"), text(lang, "0. 返回", "0. Back")];
        match picker::select_menu_interactive(text(lang, "策略与排序", "Settings & Order"), &items, 0, lang) {
            Some(0) => {
                println!("{}", text(lang, "仅允许手动发起官方登录。自动切换已停用。", "Official sign-in only. Automatic switching is off."));
                picker::wait_for_key(lang);
            }
            Some(1) => {
                let result = Snapshot::read(root).and_then(|snapshot| {
                    let expected = snapshot.accounts.iter().map(|a| a.id.clone()).collect::<Vec<_>>();
                    if let Some(ordered) = edit_order(&snapshot, &expected, false, lang) {
                        settings::save_account_order(root, &expected, &ordered)?;
                    } else { return Ok(false); }
                    Ok(true)
                });
                match result { Ok(false) => {}, Ok(true) => report(lang, Ok(())), Err(e) => report(lang, Err(e)) }
            }
            _ => break,
        }
    }
}

pub(super) fn show_experiments(root: &Path, lang: Lang) {
    loop {
        let enabled = match experiments::read(root) {
            Ok(value) => value,
            Err(e) => { report(lang, Err(e)); return; }
        };
        print!("\x1b[2J\x1b[H");
        println!("{}\n", experiments::description(lang));
        let items = [
            format!("1. {}: {}", text(lang, "界面汉化", "Chinese interface"), if enabled { text(lang, "开启", "On") } else { text(lang, "关闭", "Off") }),
            text(lang, "2. 在当前终端维持汉化", "2. Maintain translation in this terminal").into(),
            text(lang, "0. 返回", "0. Back").into(),
        ];
        match menu(lang, text(lang, "实验功能", "Experimental Features"), &items, 0) {
            Some(0) => report(lang, experiments::configure(root, !enabled)),
            Some(1) => {
                if !enabled {
                    println!("{}", text(lang, "请先开启界面汉化。", "Turn on Chinese interface first."));
                } else if !cfg!(any(target_os = "macos", target_os = "windows")) {
                    println!("{}", text(lang, "App 汉化仅支持 Windows 和 macOS。", "App translation is available only on Windows/macOS."));
                } else {
                    match experiments::run_foreground(root, lang) {
                        Ok(message) => println!("{message}"),
                        Err(e) => println!("{}", text(lang, "无法启动汉化续期，请检查实验功能设置。", e.message)),
                    }
                }
                picker::wait_for_key(lang);
            }
            _ => break,
        }
    }
}

#[derive(Debug)]
struct OrderDraft { rows: Vec<(String, String, bool)>, selected: usize }
impl OrderDraft {
    fn move_selected(&mut self, up: bool) {
        if self.rows.is_empty() { return; }
        let next = if up { self.selected.saturating_sub(1) } else { (self.selected + 1).min(self.rows.len() - 1) };
        self.rows.swap(self.selected, next); self.selected = next;
    }
    fn ids(&self) -> Vec<String> { self.rows.iter().filter(|r| r.2).map(|r| r.0.clone()).collect() }
}

fn edit_order(snapshot: &Snapshot, initial: &[String], candidates: bool, lang: Lang) -> Option<Vec<String>> {
    let all = snapshot.accounts.iter().map(|a| &a.id).collect::<Vec<_>>();
    let ids = initial.iter().filter(|id| all.contains(id)).chain(all.iter().copied().filter(|id| !initial.contains(id)));
    let mut draft = OrderDraft { rows: ids.map(|id| {
        let a = snapshot.select(id).unwrap();
        let state = if a.disabled || a.validation_blocked || a.quota.as_ref().is_some_and(|q| q.is_forbidden) { text(lang, "（不可用）", " (unavailable)") } else { "" };
        (id.clone(), format!("{}{}", terminal_text(&a.email), state), !candidates || initial.contains(id))
    }).collect(), selected: 0 };
    let Some(_raw) = RawTerminal::enter() else { return None; };
    loop {
        print!("\x1b[2J\x1b[H\x1b[?25l");
        println!("\x1b[1m{}\x1b[0m", if candidates { text(lang, "候选账号与排序", "Candidates & Order") } else { text(lang, "账号列表顺序", "Account list order") });
        println!("{}", text(lang, "↑↓ 选择  Shift+↑↓ / U/D 调整顺序  Enter/→ 确认  Esc/← 取消", "Up/Down select  Shift+Up/Down or U/D reorder  Enter/Right apply  Esc/Left cancel"));
        if candidates { println!("{}", text(lang, "空格选择候选账号；顺序仅对选中的账号生效。", "Space selects a candidate. Only checked accounts enter the policy.")); }
        let visible = picker::get_terminal_height().saturating_sub(6).max(1);
        let start = draft.selected.saturating_sub(visible - 1);
        for (i, (_, label, included)) in draft.rows.iter().enumerate().skip(start).take(visible) {
            let label = picker::truncate_display_width(label, picker::get_terminal_width().saturating_sub(14));
            println!("{} {:>3}. {} {}", if i == draft.selected { "➤" } else { " " }, i + 1, if candidates { if *included { "[x]" } else { "[ ]" } } else { "" }, label);
        }
        if draft.rows.is_empty() { println!("{}", text(lang, "暂无账号。", "No saved accounts.")); }
        let _ = io::stdout().flush();
        match picker::read_key_action() {
            KeyAction::Cancel | KeyAction::Char('0') => return None,
            KeyAction::Enter => return if draft.rows.is_empty() && !candidates { None } else { Some(draft.ids()) },
            KeyAction::Up if !draft.rows.is_empty() => draft.selected = if draft.selected == 0 { draft.rows.len() - 1 } else { draft.selected - 1 },
            KeyAction::Down if !draft.rows.is_empty() => draft.selected = (draft.selected + 1) % draft.rows.len(),
            KeyAction::Home => draft.selected = 0,
            KeyAction::End => draft.selected = draft.rows.len().saturating_sub(1),
            KeyAction::MoveUp | KeyAction::Char('u' | 'U') => draft.move_selected(true),
            KeyAction::MoveDown | KeyAction::Char('d' | 'D') => draft.move_selected(false),
            KeyAction::Char(' ') if candidates && !draft.rows.is_empty() => draft.rows[draft.selected].2 = !draft.rows[draft.selected].2,
            KeyAction::SelectIndex(i) if i < draft.rows.len() => draft.selected = i,
            _ => {},
        }
    }
}

pub(super) fn show_updates(lang: Lang) {
    print!("\x1b[2J\x1b[H");
    println!("{}", text(lang, "正在检查更新…", "Checking for updates…"));
    match settings::check_update(false, lang) {
        Ok(result) => println!("\n{result}"),
        Err(_) => println!("{}", text(lang, "更新检查失败，请检查网络或稍后重试。", "Update check failed. Check the network and retry later.")),
    }
    picker::wait_for_key(lang);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moving_candidates_preserves_selection_and_stops_at_boundaries() {
        let mut draft = OrderDraft { rows: vec![("A".into(), "".into(), true), ("B".into(), "".into(), false), ("C".into(), "".into(), true)], selected: 2 };
        draft.move_selected(true); assert_eq!(draft.ids(), vec!["A", "C"]);
        draft.move_selected(true); assert_eq!(draft.ids(), vec!["C", "A"]);
        draft.move_selected(true); assert_eq!(draft.selected, 0);
        draft.move_selected(false); assert_eq!(draft.ids(), vec!["A", "C"]);
    }
}
