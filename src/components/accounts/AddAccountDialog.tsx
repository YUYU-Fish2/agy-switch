import { useState } from 'react';
import { Plus } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import ModalDialog from '../common/ModalDialog';

export default function AddAccountDialog({ onAdd, showText = true }: {
    onAdd: (email: string) => Promise<void>;
    showText?: boolean;
}) {
    const { t } = useTranslation();
    const [open, setOpen] = useState(false);
    const [email, setEmail] = useState('');
    const [busy, setBusy] = useState(false);
    const [failed, setFailed] = useState(false);
    const submit = async () => {
        if (busy) return;
        setBusy(true);
        try {
            await onAdd(email.trim());
            setEmail('');
            setOpen(false);
        } catch { setFailed(true); }
        finally { setBusy(false); }
    };
    return <>
        <button className="btn btn-sm btn-primary" type="button" title={t('accounts.add_account')}
            aria-label={t('accounts.add_account')} onClick={() => { setOpen(true); setFailed(false); }}>
            <Plus size={16} />{showText && t('accounts.add_account')}
        </button>
        <ModalDialog isOpen={open} title={t('accounts.add_account')} type="confirm"
            confirmText={busy ? t('common.loading') : t('common.save')} onConfirm={submit}
            onCancel={() => { if (!busy) setOpen(false); }}>
            <div className="space-y-3 text-left text-sm">
                <p>{t('accounts.email_hint')}</p>
                <input autoFocus aria-label={t('accounts.local_email')} placeholder="name@example.com"
                    className="input input-bordered w-full" maxLength={254} type="email" disabled={busy}
                    value={email} onChange={e => { setEmail(e.target.value); setFailed(false); }}
                    onKeyDown={e => { if (e.key === 'Enter' && !e.nativeEvent.isComposing) void submit(); }} />
                {failed && <p role="alert" className="text-error">{t('accounts.add_failed_local')}</p>}
            </div>
        </ModalDialog>
    </>;
}
