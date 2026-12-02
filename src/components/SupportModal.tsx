import { invoke } from '@tauri-apps/api/core';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import {
  CheckIcon,
  CopyIcon,
  ExternalLinkIcon,
  SmartScreenShieldIcon,
  SupportHeartIcon,
  WinCloseIcon,
} from './icons/KitIcons';
import { useEffect, useRef, useState } from 'react';
import { TRANSLATIONS } from '../i18n/translations';
import { useAppStore } from '../store/useAppStore';

const DONATE_LINKS = {
  rf: [
    { label: 'CloudTips', url: 'https://pay.cloudtips.ru/p/kitflow' },
    { label: 'Boosty', url: 'https://boosty.to/kitflow' },
    { label: 'Telegram Tribute', url: 'https://t.me/tribute/app?startapp=kitflow' },
  ],
  global: [
    { label: 'Ko-fi', url: 'https://ko-fi.com/kitflow' },
    { label: 'GitHub Sponsors', url: 'https://github.com/sponsors/peexthree' },
  ],
  crypto: [
    { label: 'TON', address: 'UQC-kitflow-ton-donation-address-placeholder' },
    { label: 'USDT (TRC20)', address: 'TKitFlowUsdtTrc20DonationAddressPlaceholder' },
  ],
};

export function SupportModal() {
  const activeModal = useAppStore((s) => s.activeModal);
  const setActiveModal = useAppStore((s) => s.setActiveModal);
  const lang = useAppStore((s) => s.settings.language);
  const t = TRANSLATIONS[lang];

  const dialogRef = useRef<HTMLDialogElement | null>(null);
  const [copiedKey, setCopiedKey] = useState<string | null>(null);

  const isOpen = activeModal === 'support';

  useEffect(() => {
    const dlg = dialogRef.current;
    if (!dlg) return;
    if (isOpen && !dlg.open) {
      dlg.showModal();
    } else if (!isOpen && dlg.open) {
      dlg.close();
    }
  }, [isOpen]);

  const handleCopy = async (key: string, value: string) => {
    try {
      await writeText(value);
      setCopiedKey(key);
      setTimeout(() => setCopiedKey(null), 1800);
    } catch {
      // ignore
    }
  };

  return (
    <dialog
      ref={dialogRef}
      aria-labelledby="support-title"
      onClose={() => setActiveModal(null)}
      className="w-[348px]"
    >
      <div className="space-y-3.5 p-4 text-xs">
        <div className="flex items-center justify-between">
          <h1 id="support-title" className="flex items-center gap-2 text-sm font-semibold text-zinc-100">
            <SupportHeartIcon size={16} className="text-pink-400" />
            {t.supportTitle}
          </h1>
          <button
            type="button"
            autoFocus
            onClick={() => dialogRef.current?.close()}
            aria-label={t.close}
            className="group rounded-lg p-1 text-zinc-400 hover:bg-white/10 hover:text-zinc-100"
          >
            <WinCloseIcon size={15} />
          </button>
        </div>

        <div className="rounded-xl border border-amber-500/25 bg-amber-500/10 p-3">
          <p className="flex items-center gap-1.5 font-semibold text-amber-200">
            <SmartScreenShieldIcon size={16} className="shrink-0 text-amber-400" />
            {t.supportGoalTitle}
          </p>
          <p className="mt-1 text-[11px] leading-relaxed text-zinc-300">{t.supportGoalDesc}</p>
        </div>

        <div className="space-y-2">
          <p className="text-[11px] font-medium text-zinc-400">{t.rfMethods}</p>
          <div className="grid grid-cols-3 gap-1.5">
            {DONATE_LINKS.rf.map((item) => (
              <button
                key={item.label}
                type="button"
                onClick={() => void invoke('open_external_target', { target: item.url })}
                className="group inline-flex items-center justify-center gap-1 rounded-lg bg-white/8 px-2 py-2 text-[11px] font-semibold text-zinc-100 hover:bg-white/14"
              >
                <span className="truncate">{item.label}</span>
                <ExternalLinkIcon size={12} className="shrink-0 text-zinc-400" />
              </button>
            ))}
          </div>
        </div>

        <div className="space-y-2">
          <p className="text-[11px] font-medium text-zinc-400">{t.globalMethods}</p>
          <div className="grid grid-cols-2 gap-1.5">
            {DONATE_LINKS.global.map((item) => (
              <button
                key={item.label}
                type="button"
                onClick={() => void invoke('open_external_target', { target: item.url })}
                className="group inline-flex items-center justify-center gap-1 rounded-lg bg-white/8 px-2 py-2 text-[11px] font-semibold text-zinc-100 hover:bg-white/14"
              >
                <span>{item.label}</span>
                <ExternalLinkIcon size={12} className="shrink-0 text-zinc-400" />
              </button>
            ))}
          </div>
        </div>

        <div className="space-y-1.5">
          <p className="text-[11px] font-medium text-zinc-400">{t.cryptoMethods}</p>
          {DONATE_LINKS.crypto.map((c) => (
            <div
              key={c.label}
              className="flex items-center justify-between gap-2 rounded-lg border border-white/10 bg-black/25 px-2.5 py-1.5"
            >
              <div className="min-w-0">
                <span className="block text-[10px] font-semibold text-zinc-400">{c.label}</span>
                <span className="block truncate font-mono text-[11px] text-zinc-200">{c.address}</span>
              </div>
              <button
                type="button"
                onClick={() => void handleCopy(c.label, c.address)}
                className="group inline-flex shrink-0 items-center gap-1 rounded bg-white/10 px-2 py-1 text-[10px] font-semibold text-zinc-100 hover:bg-white/15"
              >
                {copiedKey === c.label ? (
                  <>
                    <CheckIcon size={12} active className="text-emerald-400" />
                    {t.copied}
                  </>
                ) : (
                  <>
                    <CopyIcon size={12} />
                    {t.copyAddress}
                  </>
                )}
              </button>
            </div>
          ))}
        </div>
      </div>
    </dialog>
  );
}
