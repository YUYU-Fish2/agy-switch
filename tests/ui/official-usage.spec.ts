import { expect, test } from '@playwright/test';
import { setupSettingsFixture } from './settings-fixture';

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
