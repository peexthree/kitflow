import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  ChangelogIcon,
  LogoDropIcon,
  PinIcon,
  PinOffIcon,
  ScreenOcrIcon,
  SettingsIcon,
  SupportHeartIcon,
  WinCloseIcon,
  WinMinimizeIcon,
} from './components/icons/KitIcons';
import { useEffect } from 'react';
import { ActionPanel } from './components/ActionPanel';
import { ChangelogModal } from './components/ChangelogModal';
import { DependencyModal } from './components/DependencyModal';
import { Dropzone } from './components/Dropzone';
import { OcrOverlay } from './components/OcrOverlay';
import { OcrResultModal } from './components/OcrResultModal';
import { QueueProgress } from './components/QueueProgress';
import { SettingsModal } from './components/SettingsModal';
import { SupportFooter } from './components/SupportFooter';
import { SupportModal } from './components/SupportModal';
import { UpdateBanner } from './components/UpdateBanner';
import { TRANSLATIONS } from './i18n/translations';
import { useAppStore } from './store/useAppStore';
import type {
  DownloadProgressPayload,
  FilesFromContextMenuPayload,
  JobProgressPayload,
  OcrResultPayload,
} from './types/ipc';

export function App() {
  const mode = new URLSearchParams(window.location.search).get('mode');
  if (mode === 'ocr-overlay') {
    return <OcrOverlay />;
  }

  return <MainDropzoneApp />;
}

function MainDropzoneApp() {
  const settings = useAppStore((s) => s.settings);
  const appVersion = useAppStore((s) => s.appVersion);
  const hydrateInitial = useAppStore((s) => s.hydrateInitial);
  const addFilePaths = useAppStore((s) => s.addFilePaths);
  const setJobProgress = useAppStore((s) => s.setJobProgress);
  const setJobError = useAppStore((s) => s.setJobError);
  const setDownloadProgress = useAppStore((s) => s.setDownloadProgress);
  const setAlwaysOnTopLocal = useAppStore((s) => s.setAlwaysOnTopLocal);
  const setOcrResult = useAppStore((s) => s.setOcrResult);
  const toggleAlwaysOnTop = useAppStore((s) => s.toggleAlwaysOnTop);
  const setActiveModal = useAppStore((s) => s.setActiveModal);
  const loadChangelog = useAppStore((s) => s.loadChangelog);
  const checkForUpdates = useAppStore((s) => s.checkForUpdates);

  const t = TRANSLATIONS[settings.language];

  useEffect(() => {
    void hydrateInitial();

    const unlisteners: Promise<() => void>[] = [
      listen<JobProgressPayload>('job-progress', (e) => setJobProgress(e.payload)),
      listen<DownloadProgressPayload>('download-progress', (e) =>
        setDownloadProgress(e.payload),
      ),
      listen<FilesFromContextMenuPayload>('files-from-context-menu', (e) =>
        addFilePaths(e.payload.paths),
      ),
      listen<boolean>('always-on-top-changed', (e) => setAlwaysOnTopLocal(e.payload)),
      listen<OcrResultPayload>('ocr-result', (e) => setOcrResult(e.payload)),
      listen<string>('ocr-error', (e) => setJobError(e.payload)),
      listen<void>('trigger-update-check', () => {
        void checkForUpdates(false).catch(() => {});
      }),
    ];

    const onPaste = async (e: ClipboardEvent) => {
      if (useAppStore.getState().jobRunning) return;
      const target = e.target as HTMLElement | null;
      if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA')) return;
      const items = e.clipboardData?.items;
      if (!items) return;
      for (const item of Array.from(items)) {
        if (item.type.startsWith('image/')) {
          const blob = item.getAsFile();
          if (!blob) continue;
          e.preventDefault();
          const ext = item.type.split('/')[1]?.replace('jpeg', 'jpg') || 'png';
          const buf = await blob.arrayBuffer();
          try {
            const savedPath = await invoke<string>('save_clipboard_image', {
              bytes: Array.from(new Uint8Array(buf)),
              ext,
            });
            addFilePaths([savedPath]);
          } catch (err) {
            setJobError(err instanceof Error ? err.message : String(err));
          }
          break;
        }
      }
    };
    window.addEventListener('paste', onPaste);

    return () => {
      window.removeEventListener('paste', onPaste);
      for (const p of unlisteners) {
        void p.then((fn) => fn());
      }
    };
  }, [
    hydrateInitial,
    addFilePaths,
    setJobProgress,
    setJobError,
    setDownloadProgress,
    setAlwaysOnTopLocal,
    setOcrResult,
    checkForUpdates,
  ]);

  const handleMinimize = () => {
    void getCurrentWindow().minimize();
  };

  const handleCloseToTray = () => {
    void getCurrentWindow().close();
  };

  return (
    <div className="flex h-screen w-full flex-col overflow-hidden bg-[#111318] text-zinc-100 select-none">
      {/* 36px Header bar */}
      <header
        data-tauri-drag-region
        className="ui-chrome flex h-9 shrink-0 items-center justify-between border-b border-white/8 bg-[#151820] px-2.5"
      >
        <div data-tauri-drag-region className="group flex items-center gap-1.5">
          <div className="flex h-5 w-5 items-center justify-center rounded-md bg-white/[0.06] ring-1 ring-white/10">
            <LogoDropIcon size={15} />
          </div>
          <span data-tauri-drag-region className="text-xs font-bold tracking-tight text-zinc-100">
            {t.appName}
          </span>
          <span className="rounded bg-white/8 px-1 py-0.5 font-mono text-[9px] text-zinc-400">
            v{appVersion}
          </span>
        </div>

        <div className="flex items-center gap-0.5">
          <button
            type="button"
            onClick={() => void toggleAlwaysOnTop()}
            title={settings.alwaysOnTop ? t.unpinWindow : t.pinWindow}
            aria-label={settings.alwaysOnTop ? t.unpinWindow : t.pinWindow}
            aria-pressed={settings.alwaysOnTop}
            className={`group rounded-md p-1.5 transition ${
              settings.alwaysOnTop
                ? 'bg-cyan-500/20 text-cyan-300'
                : 'text-zinc-400 hover:bg-white/10 hover:text-zinc-100'
            }`}
          >
            {settings.alwaysOnTop ? (
              <PinIcon size={14} active />
            ) : (
              <PinOffIcon size={14} />
            )}
          </button>

          <button
            type="button"
            onClick={() =>
              void invoke('start_screen_ocr').catch((err) =>
                setJobError(err instanceof Error ? err.message : String(err)),
              )
            }
            title={`${t.screenOcr} (${settings.hotkey})`}
            aria-label={t.screenOcr}
            className="group rounded-md p-1.5 text-zinc-400 transition hover:bg-white/10 hover:text-cyan-300"
          >
            <ScreenOcrIcon size={14} />
          </button>

          <button
            type="button"
            onClick={() => void loadChangelog()}
            title={t.changelog}
            aria-label={t.changelog}
            className="group rounded-md p-1.5 text-zinc-400 transition hover:bg-white/10 hover:text-zinc-100"
          >
            <ChangelogIcon size={14} />
          </button>

          <button
            type="button"
            onClick={() => setActiveModal('settings')}
            title={t.settings}
            aria-label={t.settings}
            className="group rounded-md p-1.5 text-zinc-400 transition hover:bg-white/10 hover:text-zinc-100"
          >
            <SettingsIcon size={14} />
          </button>

          <button
            type="button"
            onClick={() => setActiveModal('support')}
            title={t.support}
            aria-label={t.support}
            className="group rounded-md p-1.5 text-pink-400/90 transition hover:bg-pink-500/15 hover:text-pink-300"
          >
            <SupportHeartIcon size={14} />
          </button>

          <span className="mx-0.5 h-3.5 w-px bg-white/10" />

          <button
            type="button"
            onClick={handleMinimize}
            aria-label="Minimize"
            className="group rounded-md p-1.5 text-zinc-400 transition hover:bg-white/10 hover:text-zinc-100"
          >
            <WinMinimizeIcon size={14} />
          </button>

          <button
            type="button"
            onClick={handleCloseToTray}
            aria-label="Hide to tray"
            className="group rounded-md p-1.5 text-zinc-400 transition hover:bg-rose-500/20 hover:text-rose-300"
          >
            <WinCloseIcon size={14} />
          </button>
        </div>
      </header>

      {/* Main content */}
      <main className="scroller flex flex-1 flex-col gap-3 overflow-y-auto p-3 select-text">
        <UpdateBanner />
        <Dropzone />
        <ActionPanel />
        <QueueProgress />
        <SupportFooter />
      </main>

      <DependencyModal />
      <SettingsModal />
      <SupportModal />
      <ChangelogModal />
      <OcrResultModal />
    </div>
  );
}

export default App;
