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
```

## Sign-in and usage

The default App action opens official sign-in. Windows may use a matching Chrome
profile and an interactive agy console. The IDE target opens the IDE. The explicit
agy target requires a usable Windows profile. A successful launch returns
`switched: false` with status `chrome_login` or `client_login`. This is a pending
handoff. Verify the actual account in the official client.

`current` reports a historical selection. `quota` reads local observations.
`refresh` rejects selectors and calls `agy usage --json` once for the active CLI session.
It uses `agy login --status` to [verify grouped results](account-scopes.md). JSON includes
source, observation time, sanitized rows and an optional matched account ID.
No internal account endpoint is used as a fallback.

## Passive quota updates

Optionally add the following entry in `~/.gemini/antigravity-cli/settings.json`.
Use the absolute path to your trusted Switch console executable. The example uses
a path without spaces. Keep the other settings and back up the file first.
Do not replace an existing custom command without reviewing it.

```json
{
  "statusLine": {
    "type": "command",
    "command": "C:\\Tools\\agy-switch.exe statusline",
    "stack_with_default": true
  }
}
```

Restart the interactive CLI to pick up the change. The helper consumes JSON on
standard input, prints nothing and quietly skips missing or invalid data.
The built-in status line stays enabled. Remove only this entry before uninstalling
Switch or to disable the integration. See [cache behavior](account-scopes.md#passive-cli-quota-updates).

Test with `node scripts/test-statusline.mjs PATH_TO_SWITCH_CONSOLE`. The test
uses an isolated temporary data folder and synthetic StatusLine payloads.

## Policy, ordering and updates

The effective automatic policy is always disabled. Enabling it fails. Other policy
fields remain for compatibility. Account order still requires every saved ID exactly
once. Update checks do not install software.

## Verification

Use a temporary `ABV_DATA_DIR` and synthetic accounts. Run the Rust tests for
`modules::official`, `modules::chrome_profiles`, `modules::auto_switch`,
`modules::quota_refresh` and `cli::tests`. No live login or quota check is required.
