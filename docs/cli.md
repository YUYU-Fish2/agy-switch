# agy-switch CLI (`agy-switch`)

The CLI and desktop share local email records. The official Google `agy` runtime
handles login and usage. Switch never requests tokens in the terminal.

Reported Gemini 4 Argon and Gemini 4 Carbon quota keep their own pools in account
tables and quota details; they do not replace the shared Gemini figures. Missing observations
remain unknown. See [quota pool data sources and verification limits](quota-pools.md).

## Install and run

- **macOS:** the [Homebrew cask](homebrew.md) installs `agy-switch`. A manual installation includes the console executable at `"/Applications/AntiGravity Switch.app/Contents/MacOS/agy-switch"`.
- **Windows:** the installer includes console `agy-switch.exe` beside the desktop executable; the release also offers a standalone console ZIP. Open PowerShell in that directory and run `.\agy-switch.exe`. The console executable preserves normal shell waiting, stdout/stderr and `$LASTEXITCODE`; use it instead of scripting the GUI-subsystem executable. [Windows guide](windows.md)
- **Linux:** the deb installs `/usr/bin/agy-switch`; a console tarball is also available. Cached reads and terminal interaction do not require a display, but the executable still needs GTK/WebKitGTK runtime libraries. [Linux guide](linux.md)

For a local build:

```sh
npm ci
npm run build
cargo build --locked --manifest-path src-tauri/Cargo.toml --bin agy-switch
./src-tauri/target/debug/agy-switch
```

Use ↑/↓ to select, Enter/→ to enter and Esc/← to return. Number shortcuts, j/k and q remain supported. Terminal input is restored on exit. In a pipe, bare `agy-switch` prints help. Launching the original desktop executable without arguments preserves GUI startup.

Account pickers show only the rows that fit the terminal. The selected account stays visible while using arrows, Home/End or resizing; numbering still refers to the full saved list. Narrow terminals use a compact account list, with quota details available from the account menu.

Policy editing, ordering and update checks described below are available from **4.9.0**. Older v4.8.1 binaries do not include them. Check `agy-switch --version` before using these commands.

## Commands

```sh
agy-switch                      # interactive dashboard on all three platforms
agy-switch stats                # local usage and cached-price estimates
agy-switch stats --json
agy-switch refresh --json       # explicit usage of the current official CLI session
agy-switch accounts list
agy-switch current --json
agy-switch current --target ide --json
agy-switch quota                       # current account's cached quota
agy-switch quota user@example.com --json
agy-switch switch ACCOUNT_ID
agy-switch switch user@example.com --target app --json
agy-switch switch ACCOUNT_ID --target ide
agy-switch switch ACCOUNT_ID --target agy   # Windows profile sign-in, CLI only
agy-switch policy show --json
agy-switch policy set --mode wait --strategy priority --reserve 10 --minimum 30 --model gemini
agy-switch policy order ACCOUNT_C ACCOUNT_B --json
agy-switch accounts order ACCOUNT_B ACCOUNT_A ACCOUNT_C --json
agy-switch update check --json
agy-switch experiments show --json
agy-switch experiments translation on
agy-switch experiments translation off
agy-switch experiments run             # keep App translation active in foreground
```

## Sign-in and usage

The default App action opens official sign-in. Windows may use a matching Chrome
profile and an interactive agy console. The IDE target opens the IDE. The explicit
agy target requires a usable Windows profile. A successful launch returns
`switched: false` with status `chrome_login` or `client_login`. This is a pending
handoff. Verify the actual account in the official client.

`current` reports a historical selection. `quota` reads local observations.
`refresh` invokes only `agy usage --json` and rejects selectors. JSON includes
source, observation time, sanitized rows and an optional matched account ID.
No internal account endpoint is used as a fallback.

## Policy, ordering and updates

The effective automatic policy is always disabled. Enabling it fails. Other policy
fields remain for compatibility. Account order still requires every saved ID exactly
once. Update checks do not install software.

## Experimental Features

The experimental commands above are available from 4.10.1. **Experimental Features** is a primary terminal menu; its secondary **Chinese interface** switch shares the desktop setting. `show` reads local saved state without connecting to the App; `on|off` saves only Switch's own flag. Keep Switch desktop running, or use the explicit foreground `experiments run` command for CLI-only use on Windows/macOS. Ctrl+C stops that runner without starting a background service or changing the saved switch. Without another runner, text restores when the last 15-second lease expires.

Translation applies only to the standalone Antigravity App. Runtime injection replaces known UI labels without modifying installation/source files, client permissions or accounts, or uploading conversations; executing a script in App pages is not risk-free. Antigravity IDE, `agy` CLI, VS Code and JetBrains plugins are unaffected. See [App translation](app-experiments.md) for compatibility and scope.

## Verification

Use a temporary `ABV_DATA_DIR` and synthetic accounts. Run the Rust tests for
`modules::official`, `modules::chrome_profiles`, `modules::auto_switch`,
`modules::quota_refresh` and `cli::tests`. No live login or quota check is required.
