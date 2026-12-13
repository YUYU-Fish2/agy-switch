import type { Account } from '../types/account';
import { request as invoke } from '../utils/request';
import type { DashboardSnapshot } from '../utils/accountDashboard';

export async function listAccounts(): Promise<Account[]> {
    const response = await invoke<any>('list_accounts');
    // 如果返回的是对象格式 { accounts: [...] }, 则取其 accounts 属性
    if (response && typeof response === 'object' && Array.isArray(response.accounts)) {
        return response.accounts;
    }
    // 否则直接返回响应内容（假设为数组）
    return response || [];
}

/** Read-only account-index snapshot; does not refresh, switch, repair or return tokens. */
export async function getAccountDashboardSnapshot(): Promise<DashboardSnapshot> {
    return await invoke<DashboardSnapshot>('get_account_dashboard_snapshot');
}

export async function getCurrentAccount(targetIde?: string): Promise<Account | null> {
    return await invoke('get_current_account', { targetIde });
}

export async function addAccount(email: string): Promise<Account> {
    return await invoke('add_account', { email });
}

export async function deleteAccount(accountId: string): Promise<void> {
    return await invoke('delete_account', { accountId });
}

export async function deleteAccounts(accountIds: string[]): Promise<void> {
    return await invoke('delete_accounts', { accountIds });
}

export type SwitchOutcome = 'chrome_login' | 'client_login';

export async function switchAccount(accountId: string, targetIde?: string): Promise<SwitchOutcome> {
    return await invoke<SwitchOutcome>('switch_account', { accountId, targetIde });
}

export interface OfficialUsage {
    source: string;
    observed_at: number;
    account_id: string | null;
    rows: { name: string; remaining_fraction: number | null; remaining_amount: number | null; reset_time: string | null; disabled: boolean }[];
}

export function queryUsage(): Promise<OfficialUsage> {
    return invoke('query_official_usage');
}

export async function reorderAccounts(accountIds: string[]): Promise<void> {
    return await invoke('reorder_accounts', { accountIds });
}

// 自定义标签相关
export async function updateAccountLabel(accountId: string, label: string): Promise<void> {
    return await invoke('update_account_label', { accountId, label });
}