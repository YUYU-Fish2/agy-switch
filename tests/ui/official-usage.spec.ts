import { expect, test } from '@playwright/test';
import { setupSettingsFixture } from './settings-fixture';

test('account page reloads local observations on focus or request', async ({ page }) => {
    await page.addInitScript(setupSettingsFixture, { language: 'zh' });
    await page.goto('/accounts');
    const button = page.getByRole('button', { name: '刷新全部缓存' });
    await expect(button).toBeEnabled();
    const count = (name: string) => page.evaluate(name => (window as any).__settingsFixture.calls.filter((call: any) => call.command === name).length, name);
    const valuations = await count('get_account_quota_valuations');
    const before = await count('list_accounts');
    await button.click();
    await expect.poll(() => count('list_accounts')).toBeGreaterThan(before);
    const after = await count('list_accounts');
    await page.evaluate(() => window.dispatchEvent(new Event('focus')));
    await expect.poll(() => count('list_accounts')).toBeGreaterThan(after);
    expect(await count('get_account_quota_valuations')).toBe(valuations);
    expect(await count('query_official_usage')).toBe(0);
    expect(await count('switch_account')).toBe(0);
});

test('manual CLI usage displays anonymous buckets without selecting an account', async ({ page }) => {
    await page.addInitScript(setupSettingsFixture, { language: 'zh' });
    await page.goto('/accounts');
    const check = page.getByRole('button', { name: '查当前 CLI 额度', exact: true });
    await expect(check).toBeEnabled();
    await page.evaluate(() => {
        const w = window as any;
        const ipc = w.__TAURI_INTERNALS__;
        const invoke = ipc.invoke;
        w.__usageCalls = 0;
        ipc.invoke = (command: string, args: unknown) => {
            if (command !== 'query_official_usage') return invoke(command, args);
            w.__usageCalls++;
            return Promise.resolve({
                source: 'agy usage --json', observed_at: 1700000000, account_id: null,
                rows: [
                    { name: 'gemini-5h', remaining_fraction: 0, remaining_amount: null, reset_time: null, disabled: false },
                    { name: 'gemini-weekly', remaining_fraction: 0.75, remaining_amount: null, reset_time: null, disabled: false },
                ],
            });
        };
    });
    await check.click();
    await expect(page.getByText('仅显示本次 CLI 结果，未更新账号缓存。')).toBeVisible();
    await expect(page.getByText('gemini-5h', { exact: true })).toBeVisible();
    await expect(page.getByText('0%', { exact: true }).first()).toBeVisible();
    await expect(page.getByText('75%', { exact: true }).first()).toBeVisible();
    expect(await page.evaluate(() => (window as any).__usageCalls)).toBe(1);
    expect(await page.evaluate(() => (window as any).__settingsFixture.calls
        .some((call: any) => call.command === 'switch_account'))).toBe(false);
});

for (const view of ['grid', 'list']) {
    test('CLI pools render without model rows in ' + view, async ({ page }) => {
        await page.addInitScript(setupSettingsFixture, { language: 'zh' });
        await page.addInitScript(view => {
            localStorage.setItem('accounts_view_mode', view);
            localStorage.setItem('accounts_quota_window', '5h');
            const ipc = (window as any).__TAURI_INTERNALS__;
            const invoke = ipc.invoke;
            ipc.invoke = async (command: string, args: unknown) => {
                if (command !== 'list_accounts') return invoke(command, args);
                return [{ id: 'fixture', email: 'fixture@example.invalid', protected_models: [], created_at: 1, last_used: 1,
                    quota: { models: [], last_updated: Math.floor(Date.now() / 1000),
                        quota_groups: ['gemini', '3p'].map((pool, i) => ({
                            display_name: i ? 'Claude / GPT' : 'Gemini',
                            buckets: ['5h', 'weekly'].map(window => ({
                                bucket_id: pool + '-' + window, window, remaining_fraction_known: true,
                                remaining_fraction: window === '5h' ? (i ? 0 : .9) : (i ? .7 : .3),
                                reset_time: new Date(Date.now() + 3600000).toISOString(),
                            })),
                        })),
                    },
                }];
            };
        }, view);
        await page.goto('/accounts');
        const gemini = page.locator('div[title="Gemini (共享池)"]');
        const other = page.locator('div[title="Claude / GPT (共享池)"]');
        await expect(gemini).toContainText('90%');
        await expect(other).toContainText('0%');
        await page.getByTitle('7 天配额', { exact: true }).click();
        await expect(gemini).toContainText('30%');
        await expect(other).toContainText('70%');
    });
}
