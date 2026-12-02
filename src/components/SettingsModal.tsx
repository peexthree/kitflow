import { open } from '@tauri-apps/plugin-dialog';
import { ConvertIcon, FolderOpenIcon, WinCloseIcon } from './icons/KitIcons';
import { useEffect, useRef, useState } from 'react';
import { TRANSLATIONS } from '../i18n/translations';
import { useAppStore } from '../store/useAppStore';
import type { AppLanguage, AppSettings } from '../types/ipc';

export function SettingsModal() {
  const activeModal = useAppStore((s) => s.activeModal);
  const setActiveModal = useAppStore((s) => s.setActiveModal);
  const settings = useAppStore((s) => s.settings);
  const saveSettings = useAppStore((s) => s.saveSettings);
  const checkForUpdates = useAppStore((s) => s.checkForUpdates);

  const dialogRef = useRef<HTMLDialogElement | null>(null);
  const [draft, setDraft] = useState<AppSettings>(settings);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [updateMsg, setUpdateMsg] = useState<string | null>(null);
  const [saveError, setSaveError] = useState<string | null>(null);

  const isOpen = activeModal === 'settings';
  const t = TRANSLATIONS[draft.language];

  useEffect(() => {
    if (isOpen) {
      setDraft(settings);
      setUpdateMsg(null);
      setSaveError(null);
    }
  }, [isOpen, settings]);

  useEffect(() => {
    const dlg = dialogRef.current;
    if (!dlg) return;
    if (isOpen && !dlg.open) {
      dlg.showModal();
    } else if (!isOpen && dlg.open) {
      dlg.close();
    }
  }, [isOpen]);

  const handlePickOutputFolder = async () => {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === 'string') {
      setDraft((d) => ({ ...d, outputDir: selected }));
    }
  };

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    setSaveError(null);
    try {
      await saveSettings(draft);
      dialogRef.current?.close();
    } catch (err) {
      setSaveError(err instanceof Error ? err.message : String(err));
    }
  };

  const handleCheckUpdates = async () => {
    setCheckingUpdate(true);
    setUpdateMsg(null);
    try {
      const info = await checkForUpdates(false);
      if (info && !info.available) {
        setUpdateMsg(t.upToDate);
      } else if (info?.available) {
        setUpdateMsg(t.updateAvailable(info.latestVersion));
      }
    } catch (err) {
      setUpdateMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setCheckingUpdate(false);
    }
  };

  return (
    <dialog
      ref={dialogRef}
      aria-labelledby="settings-title"
      onClose={() => setActiveModal(null)}
      className="w-[350px]"
    >
      <form onSubmit={handleSave} className="space-y-3 p-4 text-xs">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <h1 id="settings-title" className="text-sm font-semibold text-zinc-100">
              {t.settingsTitle}
            </h1>
            {draft.isPortable && (
              <span className="rounded-full bg-cyan-500/15 px-2 py-0.5 text-[10px] font-semibold text-cyan-300">
                {t.portableBadge}
              </span>
            )}
          </div>
          <button
            type="button"
            onClick={() => dialogRef.current?.close()}
            aria-label={t.close}
            className="group rounded-lg p-1 text-zinc-400 hover:bg-white/10 hover:text-zinc-100"
          >
            <WinCloseIcon size={15} />
          </button>
        </div>

        <label className="block">
          <span className="text-[11px] font-medium text-zinc-400">{t.languageLabel}</span>
          <select
            value={draft.language}
            onChange={(e) =>
              setDraft((d) => ({ ...d, language: e.target.value as AppLanguage }))
            }
            className="mt-1 w-full rounded-lg border border-white/10 bg-[#101319] px-2.5 py-1.5 text-xs text-zinc-100 outline-none focus:border-cyan-400"
          >
            <option value="ru">Русский</option>
            <option value="en">English</option>
          </select>
        </label>

        <div className="space-y-1.5">
          <span className="block text-[11px] font-medium text-zinc-400">{t.outputFolderLabel}</span>
          <div className="flex gap-1.5">
            <button
              type="button"
              onClick={() => setDraft((d) => ({ ...d, outputDir: null }))}
              className={`flex-1 rounded-lg px-2 py-1.5 text-[11px] font-medium transition ${
                draft.outputDir === null
                  ? 'bg-cyan-500/20 text-cyan-200 ring-1 ring-cyan-400/50'
                  : 'bg-white/6 text-zinc-300 hover:bg-white/10'
              }`}
            >
              {t.sameFolderOption}
            </button>
            <button
              type="button"
              onClick={handlePickOutputFolder}
              className={`group inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-[11px] font-medium transition ${
                draft.outputDir !== null
                  ? 'bg-cyan-500/20 text-cyan-200 ring-1 ring-cyan-400/50'
                  : 'bg-white/6 text-zinc-300 hover:bg-white/10'
              }`}
            >
              <FolderOpenIcon size={14} />
              {t.chooseFolder}
            </button>
          </div>
          {draft.outputDir && (
            <p className="truncate font-mono text-[10px] text-zinc-400" title={draft.outputDir}>
              {draft.outputDir}
            </p>
          )}
        </div>

        <label className="block">
          <span className="text-[11px] font-medium text-zinc-400">{t.hotkeyLabel}</span>
          <input
            type="text"
            readOnly
            value={draft.hotkey}
            onKeyDown={(e) => {
              e.preventDefault();
              if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return;
              const parts: string[] = [];
              if (e.ctrlKey) parts.push('Ctrl');
              if (e.altKey) parts.push('Alt');
              if (e.shiftKey) parts.push('Shift');
              if (e.metaKey) parts.push('Super');
              let keyName = e.key.length === 1 ? e.key.toUpperCase() : e.key;
              if (e.code.startsWith('Key')) keyName = e.code.slice(3);
              else if (e.code.startsWith('Digit')) keyName = e.code.slice(5);
              if (parts.length === 0) return;
              parts.push(keyName);
              setDraft((d) => ({ ...d, hotkey: parts.join('+') }));
            }}
            placeholder="Alt+Shift+T"
            className="mt-1 w-full cursor-pointer rounded-lg border border-white/10 bg-[#101319] px-2.5 py-1.5 font-mono text-xs text-zinc-100 outline-none focus:border-cyan-400"
          />
        </label>

        <label className="flex cursor-pointer items-center gap-2 text-zinc-200">
          <input
            type="checkbox"
            checked={draft.autostart}
            onChange={(e) => setDraft((d) => ({ ...d, autostart: e.target.checked }))}
          />
          <span>{t.autostartLabel}</span>
        </label>

        <label className="flex cursor-pointer items-start gap-2 text-zinc-200">
          <input
            type="checkbox"
            checked={draft.useDirectMl}
            onChange={(e) => setDraft((d) => ({ ...d, useDirectMl: e.target.checked }))}
            className="mt-0.5"
          />
          <span>
            <span className="block">{t.directMlLabel}</span>
            <span className="block text-[10px] text-zinc-400">{t.directMlHint}</span>
          </span>
        </label>

        <div className="flex items-center justify-between rounded-xl border border-white/10 bg-black/25 px-2.5 py-2">
          <button
            type="button"
            disabled={checkingUpdate}
            onClick={handleCheckUpdates}
            className="group inline-flex items-center gap-1.5 font-semibold text-cyan-300 hover:text-cyan-200 disabled:opacity-50"
          >
            <ConvertIcon size={14} loading={checkingUpdate} />
            {checkingUpdate ? t.checkingUpdates : t.checkUpdates}
          </button>
          {updateMsg && <span className="text-[10px] text-zinc-300">{updateMsg}</span>}
        </div>

        {saveError && <p className="text-[11px] text-rose-300">{saveError}</p>}

        <div className="flex justify-end gap-2 pt-1">
          <button
            type="button"
            onClick={() => dialogRef.current?.close()}
            className="rounded-xl bg-white/8 px-3.5 py-2 font-semibold text-zinc-200 hover:bg-white/14"
          >
            {t.cancel}
          </button>
          <button
            type="submit"
            className="rounded-xl bg-cyan-500 px-4 py-2 font-semibold text-slate-950 hover:brightness-110"
          >
            {t.save}
          </button>
        </div>
      </form>
    </dialog>
  );
}
