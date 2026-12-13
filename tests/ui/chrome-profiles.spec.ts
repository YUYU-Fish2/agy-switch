import { expect, test } from '@playwright/test';
import { setupSettingsFixture } from './settings-fixture';

test.use({ userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)' });

test('Chrome binding is integrated and sign-in stays pending', async ({ page }) => {
    await page.addInitScript(setupSettingsFixture, { language: 'en' });
    await page.goto('/accounts');
    await page.evaluate(() => {
        const w = window as any;
        const original = w.__TAURI_INTERNALS__.invoke;
        w.__chromeCalls = [];
        w.__TAURI_INTERNALS__.invoke = (cmd: string, args: unknown) => {
            if (cmd === 'manage_chrome_profile' || cmd === 'switch_account') {
                w.__chromeCalls.push([cmd, args]);
                return Promise.resolve(cmd === 'switch_account' ? 'chrome_login' : {
                    profiles: [{name: 'Backup', directory: 'Profile 3', matches: true}],
                    selected: (args as any).directory || null
                });
            }
            return original(cmd, args);
        };
    });
    await page.getByRole('button', { name: 'Edit Remark backup@example.invalid' }).click();
    await page.getByRole('combobox', { name: /Chrome profile/ }).selectOption('Profile 3');
    await expect.poll(() => page.evaluate(() => (window as any).__chromeCalls))
        .toEqual([['manage_chrome_profile', { accountId: 'fixture-1' }],
            ['manage_chrome_profile', { accountId: 'fixture-1', directory: 'Profile 3' }]]);
    await page.getByRole('button', { name: 'Cancel', exact: true }).click();
    await page.getByTitle('Open official sign-in', { exact: true }).first().click();
    await expect(page.getByText(/Enter any code only in the agy console/)).toBeVisible();
    expect(await page.evaluate(() => (window as any).__settingsFixture.calls
        .some((c: any) => c.command === 'update_account_label'))).toBe(false);
});
