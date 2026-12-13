import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');

test('desktop and terminal cannot start or configure App translation', () => {
  for (const file of ['lib.rs', 'modules/mod.rs', 'cli/mod.rs', 'cli/picker.rs', 'cli/workflows.rs']) {
    const source = read('src-tauri/src/' + file);
    assert.doesNotMatch(source, /app_experiments|app_transport|app_connection|experiments::|show_experiments|mod experiments;/);
  }
  assert.doesNotMatch(read('src-tauri/build.rs'), /get_app_experiments|set_app_translation/);
});

test('every app command has an explicit window capability', () => {
  const invoke = read('src-tauri/src/lib.rs').split('.invoke_handler(tauri::generate_handler![')[1].split('])')[0];
  const registered = [...invoke.matchAll(/::(\w+),/g)].map(([, name]) => name);
  const build = read('src-tauri/build.rs').split('const COMMANDS: &[&str] = &[')[1].split('];')[0];
  const registeredInManifest = [...build.matchAll(/"(\w+)"/g)].map(([, name]) => name);
  const main = JSON.parse(read('src-tauri/capabilities/default.json'));
  const grants = registered.map(name => `allow-${name.replaceAll('_', '-')}`);

  assert.deepEqual(registeredInManifest.sort(), [...registered].sort());
  assert.deepEqual(main.windows, ['main']);
  assert.deepEqual(main.permissions.filter(name => name.startsWith('allow-')).sort(), grants.sort());
});

test('quick dashboard is limited to the commands needed for tray interactions', () => {
  const tray = JSON.parse(read('src-tauri/capabilities/menubar.json'));
  assert.deepEqual(tray.windows, ['menubar']);
  assert.deepEqual(tray.permissions.filter(name => name.startsWith('allow-')).sort(), [
    'allow-cancel-auto-switch', 'allow-check-auto-switch-now', 'allow-get-auto-switch-config',
    'allow-get-auto-switch-status', 'allow-get-menu-bar-appearance', 'allow-get-menu-bar-snapshot',
    'allow-get-menu-bar-usage', 'allow-hide-menu-bar-dashboard', 'allow-load-config', 'allow-open-app-page',
    'allow-open-project-page', 'allow-query-official-usage', 'allow-quit-app', 'allow-set-window-theme',
    'allow-switch-account',
  ]);
});

test('the quick dashboard can read the saved language and refresh interval', () => {
  // App.tsx loads the configuration for every window, and MenuBarDashboard reads its
  // language and refresh interval; a denied load_config would silently fall back to defaults.
  assert.match(read('src/App.tsx'), /loadConfig\(\);/);
  assert.match(read('src/pages/MenuBarDashboard.tsx'), /useConfigStore/);
  assert.ok(JSON.parse(read('src-tauri/capabilities/menubar.json')).permissions.includes('allow-load-config'));
});

test('the startup theme is compatible with a policy that restricts inline scripts', () => {
  const { app } = JSON.parse(read('src-tauri/tauri.conf.json'));
  const scripts = app.security.csp.split(';').map(rule => rule.trim()).find(rule => rule.startsWith('script-src '));
  assert.equal(scripts, "script-src 'self'");
  assert.ok(!/<script\s*>/i.test(read('index.html')));
  assert.match(read('index.html'), /<script src="\/boot-theme\.js"><\/script>/);
});

test('every sign-in surface delegates to the same pending-only handoff', () => {
  const lib = read('src-tauri/src/lib.rs');
  assert.doesNotMatch(lib, /(?:auto_switch|quota_refresh|account_sync)::start|commands::(?:.*oauth|import_|export_|sync_account|fetch_account_quota|refresh_all_quotas)/);
  for (const file of ['commands/mod.rs', 'cli/mod.rs', 'cli/picker.rs']) {
    const source = read('src-tauri/src/' + file);
    assert.match(source, /official::begin_login/);
    assert.doesNotMatch(source, /switch_sync|on_account_switch|ensure_fresh_token|fetch_quota_with_retry/);
  }
  for (const file of ['tray', 'native_menu']) {
    const source = read('src-tauri/src/modules/' + file + '.rs');
    assert.match(source, /commands::switch_account/);
    assert.doesNotMatch(source, /tray:\/\/account-switched/);
  }
  assert.doesNotMatch(read('src-tauri/tauri.windows.bundle.conf.json'), /chrome-login/);
});
