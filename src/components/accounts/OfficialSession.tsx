import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import type { OfficialUsage } from '../../services/accountService';
import { request } from '../../utils/request';
import ModalDialog from '../common/ModalDialog';

type Profiles = {
    selected: string | null;
    profiles: { name: string; directory: string; matches: boolean }[];
};

export function ChromeBinding({ accountId }: { accountId: string }) {
    const { t } = useTranslation();
    const [choices, setChoices] = useState<Profiles>();
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState(false);
    useEffect(() => {
        let live = true;
        request<Profiles>('manage_chrome_profile', { accountId }).then(value => {
            if (live) setChoices(value);
        }).catch(() => { if (live) setError(true); });
        return () => { live = false; };
    }, [accountId]);
    const save = async (directory: string) => {
        setBusy(true);
        setError(false);
        try { setChoices(await request<Profiles>('manage_chrome_profile', { accountId, directory })); }
        catch { setError(true); }
        finally { setBusy(false); }
    };
    const missing = choices?.selected && !choices.profiles.some(p => p.directory === choices.selected);
    return <div className="space-y-2 border-t border-base-300 pt-3 text-left text-sm">
        <label className="block">{t('accounts.chrome_manage')}
            <select className="select select-bordered mt-2 w-full" disabled={!choices || busy}
                value={choices?.selected || ''} onChange={e => void save(e.target.value)}>
                <option value="">{t('accounts.auto_match')}</option>
                {missing && <option value={choices.selected!} disabled>{t('accounts.missing_profile')}</option>}
                {choices?.profiles.map(p => <option key={p.directory} value={p.directory}>
                    {p.name} · {p.directory}{p.matches ? ' ✓' : ''}
                </option>)}
            </select>
        </label>
        <p className="text-xs leading-5 opacity-75">{t('accounts.chrome_hint')}</p>
        {(error || missing) && <p role="alert" className="text-error">{t('accounts.chrome_failed')}</p>}
    </div>;
}

export function UsageDetails({ usage, onClose }: { usage: OfficialUsage; onClose: () => void }) {
    const { t } = useTranslation();
    const [now, setNow] = useState(Date.now());
    useEffect(() => {
        const timer = setInterval(() => setNow(Date.now()), 15000);
        return () => clearInterval(timer);
    }, []);
    return <ModalDialog isOpen title={t('accounts.usage')} type="info" onConfirm={onClose}>
        <div className="text-left text-sm">
            <p className="text-xs opacity-75">{usage.source} · {new Date(usage.observed_at * 1000).toLocaleString()}</p>
            <p className="my-2">{t(usage.account_id ? 'accounts.matched_usage' : 'accounts.session_only')}</p>
            <div className="max-h-[42vh] divide-y divide-base-300 overflow-auto">
                {usage.rows.map(r => {
                    const expired = r.reset_time && Date.parse(r.reset_time) <= now;
                    const low = !expired && !r.disabled && r.remaining_fraction !== null && r.remaining_fraction <= 0.1;
                    return <div key={r.name} className="py-2">
                        <div className="flex items-center justify-between gap-2">
                            <span className="break-all">{r.name}</span>
                            <strong className={low ? 'text-amber-600' : ''}>
                                {r.disabled ? t('accounts.usage_disabled') : expired ? '—' : r.remaining_fraction !== null
                                    ? (r.remaining_fraction * 100).toLocaleString(undefined, { maximumFractionDigits: 1 }) + '%'
                                    : r.remaining_amount ?? '—'}
                            </strong>
                        </div>
                        {low && <p className="text-xs text-amber-600">{t('accounts.low_usage')}</p>}
                        {r.reset_time && <p className="text-xs opacity-70">{expired ? t('accounts.reset_due') :
                            t('accounts.reset_expected', { time: new Date(r.reset_time).toLocaleString() })}</p>}
                    </div>;
                })}
            </div>
        </div>
    </ModalDialog>;
}
