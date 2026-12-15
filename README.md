<div align="center">
  <img src="branding/app-icon.png" width="88" height="88" alt="AntiGravity Switch icon">
  <h1>AntiGravity Switch</h1>
  <p>Manage your Antigravity accounts, switch accounts, and keep track of usage.</p>
  <p><a href="README.zh-CN.md">简体中文</a> · <a href="#installation">Install</a> · <a href="https://github.com/anglee0323/agy-switch/releases/latest">Download</a> · <a href="docs/cli.md">CLI guide</a></p>
</div>

## What it does

This branch hands sign-in to the official client. The desktop, tray and terminal share local account records. Earlier release downloads can still use the old workflow.

- Save emails and remarks, reorder accounts and review local usage and cost estimates.
- On Windows, match a Chrome profile by email or choose one under Edit Remark.
- Check usage for the current official CLI session on demand. Historical selections are unverified. Automatic switching and background quota batches are disabled.

[Account guide](docs/account-scopes.md) · [Windows sign-in](docs/windows.md#integrated-chrome-sign-in)

Screenshots below show earlier versions. Some controls have changed.

<table>
  <tr>
    <td width="72%" valign="top"><strong>Usage dashboard</strong><br><img src="docs/screenshots/2026-10-06/dashboard-en.png" alt="Usage dashboard"></td>
    <td width="28%" valign="top"><strong>macOS menu bar</strong><br><img src="docs/screenshots/2026-10-06/menu-bar-en.png" alt="macOS menu bar"></td>
  </tr>
</table>

<table>
  <tr>
    <td width="50%" valign="top"><strong>Account list</strong><br><img src="docs/screenshots/2026-10-06/accounts-list-en.png" alt="Account list"></td>
    <td width="50%" valign="top"><strong>Account cards</strong><br><img src="docs/screenshots/2026-10-06/accounts-cards-en.png" alt="Account cards"></td>
  </tr>
</table>

<table>
  <tr>
    <td width="50%" valign="top"><strong>Settings</strong><br><img src="docs/screenshots/2026-10-06/settings-en.png" alt="Settings"></td>
    <td width="50%" valign="top"><strong>Terminal dashboard</strong><br><img src="docs/screenshots/2026-10-06/cli-en.png" alt="Terminal dashboard"></td>
  </tr>
</table>

This gallery shows macOS 4.9.0; later changes are described below and in the linked guides. Menu bar usage and quotas are example data. Account remarks retain the language entered by the user. [Screenshot sources](docs/screenshots/2026-10-06/README.md)

## Installation

Download the package for your platform from **[GitHub Releases](https://github.com/anglee0323/agy-switch/releases/latest)**. The current release is **4.10.20**. The application is called AntiGravity Switch; the repository and terminal command are `agy-switch`.

| Platform | Desktop package | Terminal access |
| --- | --- | --- |
| macOS · Apple Silicon | Homebrew or macOS ARM64 ZIP | Included with Homebrew |
| Windows · x64 | Windows x64 installer | Included in the installer; separate console ZIP available |
| Linux · x64 | Linux AMD64 deb | Included in the deb; separate console tarball available |

Intel Mac, Windows ARM and Linux ARM packages are not currently provided. Linux desktop packages use Ubuntu 22.04 as the build baseline. The Linux CLI runs without a display but still requires GTK3/WebKitGTK runtime libraries.

### macOS

Install the app and CLI with Homebrew:

```sh
brew tap anglee0323/agy-switch https://github.com/anglee0323/agy-switch.git
brew install --cask anglee0323/agy-switch/agy-switch
```

Homebrew 7 and later refuses to load third-party casks until the tap is trusted. If it reports an untrusted tap, review the repository, run `brew trust --tap anglee0323/agy-switch` (or the command Homebrew prints) and retry. This is Homebrew's own check and does not change macOS signature or Gatekeeper behavior.

Alternatively, download the **macOS ARM64 ZIP**, unzip it, and move the app into Applications. [Homebrew installation and upgrades](docs/homebrew.md)

### Windows

Download and run the **Windows x64 installer** (`agy-switch-<version>-windows-x64-setup.exe`). It supports English and Simplified Chinese and installs for the current user.

For terminal use only, extract the **Windows x64 console ZIP**, open PowerShell in that folder, and run:

```powershell
.\agy-switch.exe
```

[Windows installation and troubleshooting](docs/windows.md)

### Linux

Download the **Linux AMD64 deb**, then install it using the actual filename:

```sh
sudo apt install ./agy-switch-4.10.20-linux-amd64.deb
agy-switch-desktop       # desktop app
agy-switch              # terminal dashboard
```

For terminal use only, download the **Linux AMD64 console tarball**. Desktop tray support depends on your desktop environment. [Linux dependencies and setup](docs/linux.md)

**System trust checks:** the current macOS release has no Developer ID signing or notarization, and the Windows installer has no Authenticode signing. Your system may block launch or display security prompts. Homebrew does not bypass these checks. Package SHA-256 values are listed in the release manifest; update signatures are included in the update feed. [Package verification and current limitations](docs/maintainers/4.10.20-public-acceptance.md)

## First use

1. Add an email under Accounts or use an existing record.
2. Choose Open official sign-in. A matching Chrome profile on Windows starts the official agy flow. Verify the Google email and enter any code only in the agy console.
3. Check the active account in Antigravity. CLI and App sessions may differ.
4. Choose Check CLI usage or refresh from the tray. A verified unique match updates the five-hour and weekly bars. Repeat after signing in to each account in the official CLI.

With the optional [StatusLine integration](docs/cli.md#passive-quota-updates), normal CLI use updates the matching account locally. **Reload all caches** reads saved observations without a live quota query.

Language and theme preferences apply to Switch only. This build ignores the old App translation setting.

## Everyday use

| To… | Go to… |
| --- | --- |
| Check recent usage or model costs | Dashboard; choose a date range and Token usage or Estimated cost |
| Check recent first-text latency and body output speed | Dashboard; medians from up to 10 local text responses across models and desktop/CLI, with sample count ([details](docs/response-performance.md)) |
| Choose and reorder homepage summary cards | Settings > General > Dashboard cards; selections and drag order save automatically |
| Compare five-hour and weekly quotas | Accounts; choose the quota window and list or card view |
| Estimate what a quota is worth | Accounts; enable quota value in Settings to see consumed and remaining value in USD/CNY with token equivalents ([details](docs/quota-valuation.md)) |
| Set account remarks or change account order | Accounts; edit a remark or drag an account into position |
| Configure a network proxy | Settings > General Preferences > Network proxy; follows system settings by default, changes apply automatically ([routing](docs/account-scopes.md#network-routing)) |
| Check quotas and switch without the main window | macOS menu bar, or Windows/Linux tray dashboard |
| Choose which model families the quick dashboard shows | Settings; Gemini, Claude/GPT, or both |
| Show reset countdowns | Settings; on hover, always visible, or hidden |
## Terminal use

```sh
agy-switch accounts list
agy-switch quota user@example.com
agy-switch refresh --json
agy-switch switch user@example.com
```

See the [CLI guide](docs/cli.md) for command semantics.

## Quotas, costs and updates

### Quota readings

Recorded quotas are observations. Check again when the estimated reset time arrives.

A reported Gemini 4 Argon weekly pool or Gemini 4 Carbon pool stays separate from shared Gemini quota. Visibility depends on what the account API reports. [Data sources and limits](docs/quota-pools.md)

Checks use agy login --status to verify the current session for agy usage --json. Unmatched results stay in the session view.

### Cost estimates

The estimate covers the API-equivalent cost of recorded usage using known model prices. Gemini experiment and thinking labels such as `gemini-3.8-flash-exp-b` and `Gemini 3.8 Flash (High)` use the same version's basic model rates unless the price catalog provides an exact rate. Gemini 4 Carbon/Hydrogen effort tiers and Claude 5.5 effort tiers use their own model rates. Flash Lite and media models stay separate. Unknown or conflicting rates are marked Unpriced and excluded from the estimated total. Rates are parsed once a day from Google's Gemini and Anthropic's Claude pricing pages; a page that cannot be parsed falls back to the built-in table and is reported as a warning. The desktop app refreshes its pricing cache; CLI reads use that local cache. [Pricing rules](docs/dashboard-overview.md)

### Local usage freshness

The homepage scans local records every minute while visible and when returning to the window. Scan time and latest usage-record time are separate: a background command can keep running after the model finishes replying, without generating more Antigravity tokens. Refresh rereads local records. [Dashboard details](docs/dashboard-overview.md)

### Running tasks

Switch never closes tasks or signs the client out. Running work may keep its previous session.

### Updates

In the app, check for updates and choose **Download and install** when available. Platform permissions and trust checks still apply. From 4.9.1, a Mac installation that fails system trust checks opens the release page before downloading and requires a manual update. Unattended Mac installation remains blocked by the signing limitation described above. Homebrew users can update through:

```sh
brew update
brew upgrade --cask anglee0323/agy-switch/agy-switch
```

The CLI checks for updates but does not install them. [Update behavior by platform](docs/software-updates.md)

### Local data

Data lives in ~/.antigravity_tools by default. ABV_DATA_DIR overrides this location. Secure historical records as they can contain credentials.

## Further reading and development

[CLI reference](docs/cli.md) · [macOS/Homebrew](docs/homebrew.md) · [Windows](docs/windows.md) · [Linux](docs/linux.md) · [Platform validation](docs/maintainers/native-gui-acceptance.md) · [Release checklist](docs/maintainers/release-checklist.md)

To build from source, use Node.js 22+, Rust stable and the dependencies in your platform guide:

```sh
npm ci
npm run tauri dev
```

`main` can contain maintenance changes newer than the latest public release. Source builds retain the current version number until release preparation; record `git rev-parse HEAD` to identify the code being built.

Use the [Apple Silicon source-build recipe](docs/homebrew.md#build-from-source) on macOS, `./scripts/build-windows.ps1` on Windows, or `./scripts/build-linux-deb.sh --native` / `--docker` on Linux. Native-window, CLI and package validation records are linked above; a successful build alone does not establish every real-account or desktop integration scenario.

Derived from [lbjlaq/Antigravity-Manager](https://github.com/lbjlaq/Antigravity-Manager). Licensed under [CC BY-NC-SA 4.0](LICENSE).

## Community

[LINUX DO](https://linux.do)
