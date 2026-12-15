# Official sign-in and local account records

This source build uses one shared handoff for Accounts, the tray and the terminal.
An email is a local label. New records have no usable token. Older records and
historical selections stay in place. Treat the data folder and existing backups as
sensitive. The app no longer offers credential import, export or direct switching.

| Action | What happens |
| --- | --- |
| Add | Save a local email without authenticating or selecting it. |
| Open official sign-in | Use the [Windows Chrome flow](windows.md#integrated-chrome-sign-in) when possible. Otherwise open the official App or IDE. Confirm the account there. |
| Check CLI usage | Check the signed-in CLI identity and run `agy usage --json` once for that session. The CLI may contact Google. |
| View cached quota | Read saved observations. Missing or expired values remain unknown. |
| Remove | Delete the local entry. This does not sign out the official client. |

Switch never treats opening a browser, returning a successful process exit code or
reading a CLI identity as proof of App login. Automatic switching, account sync,
scheduled checks and batch refresh are disabled even with older preferences.

The usage reader limits output to 256 KiB and waits up to 15 seconds. Concurrent
requests in one process share a query. Unknown responses, API key modes and errors
do not trigger another endpoint. An exact unique email, usable recognized windows
and a newer observation are required to update that account's quota. An intervening
sign-in request invalidates the result. Anonymous values and absolute amounts can
appear in the session view without changing an account. Reset times are estimates.

For grouped `agy usage --json` output, Switch reads only quota buckets under
`command.data.groups`. When the response omits an email, the same explicit
Google OAuth identity must appear in `agy login --status` before and after
the query (up to 3 seconds each). A changed identity cancels the result.
An unconfirmed identity or ambiguous match leaves the result session-only.
Switch ignores response text, conversation IDs and the saved selection.

Check usage manually while signed in to each account in the official CLI.
The Windows/Linux tray and Accounts page show the last observation time.
Older grouped readings are marked as historical until their individual reset
times. They do not count toward current availability or mean remaining quota.

## Network routing

Network settings default to the system proxy. Explicit HTTP/HTTPS/ALL_PROXY
environment variables take precedence. macOS system fixed proxies, Windows Internet
Settings, GNOME desktop fixed proxies and KDE kioslaverc fixed proxies are read
when constructing a client. Switch network settings apply to its own pricing and update requests. Chrome and the official client manage their own networking.

Settings also provide manual HTTP, HTTPS, SOCKS5/SOCKS5h routing and direct mode.
Mode changes apply automatically. A valid manual address applies after a short
typing pause, on leaving the field or on Enter; incomplete or invalid addresses
retain the previously applied routing. No separate Save action is needed.
PAC scripts and automatic proxy discovery are not evaluated; users with those
settings receive a message to enter the proxy tool's local HTTP or SOCKS address.
Other Linux desktops can use environment variables or the manual setting. TUN is
not required for fixed-proxy routing. New settings apply to pricing and update downloads.
