import { SupportHeartIcon, WinCloseIcon } from './icons/KitIcons';
import { TRANSLATIONS } from '../i18n/translations';
import { useAppStore } from '../store/useAppStore';

export function SupportFooter() {
  const stats = useAppStore((s) => s.stats);
  const lang = useAppStore((s) => s.settings.language);
  const dismiss = useAppStore((s) => s.dismissDonationBanner);
  const setActiveModal = useAppStore((s) => s.setActiveModal);

  const t = TRANSLATIONS[lang];

  if (stats.files_processed < 25 || stats.donation_prompt_dismissed) {
    return null;
  }

  const mbSaved = (stats.bytes_saved / (1024 * 1024)).toFixed(1);

  return (
    <footer className="mt-auto flex items-center justify-between gap-2 rounded-xl border border-pink-500/20 bg-pink-500/[0.06] px-2.5 py-2 text-[11px] text-zinc-300">
      <div className="flex min-w-0 items-center gap-1.5">
        <SupportHeartIcon size={14} className="shrink-0 text-pink-400" />
        <p className="leading-snug">
          {t.footerBanner(stats.files_processed, mbSaved)}{' '}
          <button
            type="button"
            onClick={() => setActiveModal('support')}
            className="font-semibold text-pink-300 underline decoration-pink-400/50 underline-offset-2 hover:text-pink-200"
          >
            {t.treatAuthor}
          </button>
        </p>
      </div>
      <button
        type="button"
        onClick={() => void dismiss()}
        title={t.hideForever}
        aria-label={t.hideForever}
        className="group shrink-0 rounded p-1 text-zinc-400 hover:bg-white/10 hover:text-zinc-100"
      >
        <WinCloseIcon size={13} />
      </button>
    </footer>
  );
}
