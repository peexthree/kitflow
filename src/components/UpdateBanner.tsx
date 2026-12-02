import { invoke } from '@tauri-apps/api/core';
import { UpdateArrowIcon, WinCloseIcon } from './icons/KitIcons';
import { useState } from 'react';
import { TRANSLATIONS } from '../i18n/translations';
import { useAppStore } from '../store/useAppStore';

export function UpdateBanner() {
  const updateInfo = useAppStore((s) => s.updateInfo);
  const lang = useAppStore((s) => s.settings.language);
  const [dismissed, setDismissed] = useState(false);
  const [installing, setInstalling] = useState(false);
  const [installError, setInstallError] = useState<string | null>(null);

  const t = TRANSLATIONS[lang];

  if (!updateInfo || !updateInfo.available || dismissed) return null;

  const handleInstall = async () => {
    if (!updateInfo.downloadUrl) {
      void invoke('open_external_target', { target: updateInfo.releasePageUrl });
      return;
    }
    setInstalling(true);
    setInstallError(null);
    try {
      await invoke('install_update', {
        downloadUrl: updateInfo.downloadUrl,
        isPortable: updateInfo.isPortable,
      });
    } catch (err) {
      setInstalling(false);
      setInstallError(err instanceof Error ? err.message : String(err));
    }
  };

  return (
    <div className="space-y-1 rounded-xl border border-cyan-500/30 bg-cyan-500/12 px-2.5 py-1.5 text-[11px]">
      <div className="flex items-center justify-between gap-2">
        <div className="min-w-0 flex-1">
          <p className="truncate font-semibold text-cyan-200">
            {t.updateAvailable(updateInfo.latestVersion)}
          </p>
          {updateInfo.releaseNotes && (
            <p className="truncate text-[10px] text-zinc-300" title={updateInfo.releaseNotes}>
              {t.whatsNew}: {updateInfo.releaseNotes.replace(/[#*`]/g, '').trim()}
            </p>
          )}
        </div>
        <div className="flex shrink-0 items-center gap-1">
          <button
            type="button"
            disabled={installing}
            onClick={handleInstall}
            className="group inline-flex items-center gap-1 rounded-lg bg-cyan-500 px-2.5 py-1 text-[10px] font-semibold text-slate-950 hover:brightness-110 disabled:opacity-50"
          >
            <UpdateArrowIcon size={12} loading={installing} />
            {installing ? t.updating : t.updateNow}
          </button>
          <button
            type="button"
            onClick={() => setDismissed(true)}
            aria-label={t.close}
            className="group rounded p-1 text-zinc-400 hover:bg-white/10 hover:text-zinc-100"
          >
            <WinCloseIcon size={12} />
          </button>
        </div>
      </div>
      {installError && (
        <p className="truncate text-[10px] text-rose-300" title={installError}>
          {installError}
        </p>
      )}
    </div>
  );
}
