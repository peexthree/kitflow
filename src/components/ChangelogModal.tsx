import { ChangelogIcon, WinCloseIcon } from './icons/KitIcons';
import { useEffect, useRef } from 'react';
import { TRANSLATIONS } from '../i18n/translations';
import { useAppStore } from '../store/useAppStore';

export function ChangelogModal() {
  const activeModal = useAppStore((s) => s.activeModal);
  const setActiveModal = useAppStore((s) => s.setActiveModal);
  const changelogText = useAppStore((s) => s.changelogText);
  const appVersion = useAppStore((s) => s.appVersion);
  const lang = useAppStore((s) => s.settings.language);
  const t = TRANSLATIONS[lang];

  const dialogRef = useRef<HTMLDialogElement | null>(null);
  const isOpen = activeModal === 'changelog';

  useEffect(() => {
    const dlg = dialogRef.current;
    if (!dlg) return;
    if (isOpen && !dlg.open) {
      dlg.showModal();
    } else if (!isOpen && dlg.open) {
      dlg.close();
    }
  }, [isOpen]);

  return (
    <dialog
      ref={dialogRef}
      aria-labelledby="changelog-title"
      onClose={() => setActiveModal(null)}
      className="w-[356px]"
    >
      <div className="flex max-h-[82vh] flex-col p-4 text-xs">
        <div className="mb-3 flex items-center justify-between">
          <h1 id="changelog-title" className="flex items-center gap-2 text-sm font-semibold text-zinc-100">
            <ChangelogIcon size={16} className="text-cyan-400" />
            {t.changelogTitle} (v{appVersion})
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

        <pre className="scroller overflow-y-auto whitespace-pre-wrap rounded-xl border border-white/10 bg-black/30 p-3 font-sans text-[11px] leading-relaxed text-zinc-300">
          {changelogText}
        </pre>
      </div>
    </dialog>
  );
}
