import { useEffect, useState } from 'react';
import { BrainCircuit, Sparkles } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { useConfigStore } from '../../stores/useConfigStore';
import { isQuotaStale, type groupQuotaItems } from '../../utils/menuBarQuota';
import { findBucketForWeekly, formatValuationDisplay, formatValuationStructured, type BucketValuation } from '../../utils/quotaValuation';
import { QuotaItem } from './QuotaItem';

export function GroupQuotaRows({ items, updated, valuations }: {
    items: ReturnType<typeof groupQuotaItems>;
    updated?: number;
    valuations?: BucketValuation[];
}) {
    const { t, i18n } = useTranslation();
    const config = useConfigStore(state => state.config);
    const [now, setNow] = useState(Date.now);
    useEffect(() => {
        const timer = window.setInterval(() => setNow(Date.now()), 30000);
        return () => window.clearInterval(timer);
    }, []);
    const stale = isQuotaStale(updated, config?.refresh_interval, now);
    const validTime = updated && updated > 0 && updated * 1000 <= now + 300000;
    const prefs = config?.quota_valuation;
    return <>
        {validTime && <small className="text-[10px] text-gray-500 dark:text-gray-400">
            {t(stale ? 'accounts.quota_history' : 'accounts.quota_observed', {
                time: new Date(updated * 1000).toLocaleString(i18n.language, { month: 'numeric', day: 'numeric', hour: '2-digit', minute: '2-digit' }),
            })}
        </small>}
        {items.map(item => {
            const badge = t(item.shared ? 'accounts.shared_pool' : 'accounts.dedicated_pool');
            const percentage = validTime && Date.parse(item.resetTime) > now ? item.percentage : null;
            const candidate = percentage !== null && !stale && prefs?.enabled !== false
                ? findBucketForWeekly(valuations, item.bucketId) : undefined;
            const valuation = candidate && candidate.remaining_fraction * 100 === percentage
                && Date.parse(candidate.reset_time) === Date.parse(item.resetTime) ? candidate : undefined;
            const args = [valuation, prefs?.currency ?? 'usd', prefs?.display_mode ?? 'remaining', i18n.language.startsWith('zh')] as const;
            const display = valuation && formatValuationDisplay(...args);
            return <QuotaItem key={item.id} label={
                <span className="flex items-center gap-1.5 truncate">
                    <span>{item.title}</span><span className="shrink-0">{badge}</span>
                </span>
            } title={`${item.title} (${badge})`} percentage={percentage} resetTime={item.resetTime}
                className={stale ? 'grayscale' : undefined} Icon={item.isClaude ? BrainCircuit : Sparkles}
                valuationStructured={valuation && formatValuationStructured(...args)}
                valuationLine={display?.line} valuationTitle={display?.title} />;
        })}
    </>;
}
