import { invoke } from '@tauri-apps/api/core';
import { create } from 'zustand';
import type {
  AppSettings,
  AppStats,
  DependencyTool,
  DownloadProgressPayload,
  JobProgressPayload,
  JobResult,
  OcrCapabilities,
  OcrResultPayload,
  QueuedFile,
  UpdateInfo,
} from '../types/ipc';
import { createQueuedFile } from '../utils/fileRouter';

export type ModalType = null | 'settings' | 'support' | 'changelog' | 'ocr';

interface PendingDependencyFlow {
  tools: DependencyTool[];
  currentTool: DependencyTool;
  pendingRun: () => Promise<void>;
}

export interface ActionPrefs {
  imageFormat: 'jpg' | 'png' | 'webp';
  imageQuality: number;
  imageMaxDim: number; // 0 = original
  customVideoMb: string;
  flattenWatermark: boolean;
  pageRange: string;
  trimStart: string;
  trimEnd: string;
}

interface AppStore {
  files: QueuedFile[];
  jobRunning: boolean;
  jobCancelling: boolean;
  jobProgress: JobProgressPayload | null;
  jobResult: JobResult | null;
  jobError: string | null;
  actionPrefs: ActionPrefs;

  dependencyFlow: PendingDependencyFlow | null;
  downloadProgress: DownloadProgressPayload | null;
  downloadError: string | null;

  settings: AppSettings;
  stats: AppStats;
  updateInfo: UpdateInfo | null;
  changelogText: string;
  appVersion: string;

  ocrResult: OcrResultPayload | null;
  ocrCapabilities: OcrCapabilities | null;
  activeModal: ModalType;

  // Actions
  addFilePaths: (paths: string[]) => void;
  removeFile: (id: string) => void;
  clearFiles: () => void;
  reorderFile: (fromIdx: number, toIdx: number) => void;
  setActiveModal: (modal: ModalType) => void;

  setJobProgress: (payload: JobProgressPayload) => void;
  setJobError: (err: string | null) => void;
  setActionPrefs: (patch: Partial<ActionPrefs>) => void;
  setDownloadProgress: (payload: DownloadProgressPayload) => void;
  setAlwaysOnTopLocal: (pinned: boolean) => void;
  setOcrResult: (payload: OcrResultPayload | null) => void;
  dismissResult: () => void;

  hydrateInitial: () => Promise<void>;
  refreshStats: () => Promise<void>;
  dismissDonationBanner: () => Promise<void>;
  toggleAlwaysOnTop: () => Promise<void>;
  saveSettings: (next: AppSettings) => Promise<void>;
  checkForUpdates: (silent?: boolean) => Promise<UpdateInfo | null>;
  loadChangelog: () => Promise<void>;
  loadOcrCapabilities: () => Promise<void>;

  runWithDependencies: (
    tools: DependencyTool[],
    runner: () => Promise<JobResult>,
  ) => Promise<void>;
  retryDependencyDownload: () => Promise<void>;
  cancelDependencyDownload: () => Promise<void>;
  cancelCurrentJob: () => Promise<void>;

  runOcrOnSingleImage: (path: string, lang?: string) => Promise<void>;
  rerunScreenOcr: (lang?: string) => Promise<void>;
}

const DEFAULT_SETTINGS: AppSettings = {
  language: 'ru',
  outputDir: null,
  hotkey: 'Alt+Shift+T',
  autostart: false,
  alwaysOnTop: false,
  useDirectMl: true,
  githubRepo: 'peexthree/kitflow',
  mirrorReleaseTag: 'deps-v1',
  isPortable: false,
};

const DEFAULT_STATS: AppStats = {
  files_processed: 0,
  bytes_saved: 0,
  donation_prompt_dismissed: false,
};

export const useAppStore = create<AppStore>((set, get) => ({
  files: [],
  jobRunning: false,
  jobCancelling: false,
  jobProgress: null,
  jobResult: null,
  jobError: null,
  actionPrefs: {
    imageFormat: 'jpg',
    imageQuality: 90,
    imageMaxDim: 0,
    customVideoMb: '15',
    flattenWatermark: true,
    pageRange: '',
    trimStart: '0',
    trimEnd: '',
  },

  dependencyFlow: null,
  downloadProgress: null,
  downloadError: null,

  settings: DEFAULT_SETTINGS,
  stats: DEFAULT_STATS,
  updateInfo: null,
  changelogText: '',
  appVersion: '0.1.5',

  ocrResult: null,
  ocrCapabilities: null,
  activeModal: null,

  addFilePaths: (paths) =>
    set((state) => {
      const existing = new Set(state.files.map((f) => f.path.toLowerCase()));
      const additions: QueuedFile[] = [];
      for (const p of paths) {
        const trimmed = p.trim();
        if (!trimmed) continue;
        if (!existing.has(trimmed.toLowerCase())) {
          existing.add(trimmed.toLowerCase());
          additions.push(createQueuedFile(trimmed));
        }
      }
      if (additions.length === 0) return state;
      return {
        files: [...state.files, ...additions],
        jobResult: null,
        jobError: null,
      };
    }),

  removeFile: (id) =>
    set((state) => ({
      files: state.files.filter((f) => f.id !== id),
    })),

  clearFiles: () =>
    set({
      files: [],
      jobResult: null,
      jobError: null,
    }),

  reorderFile: (fromIdx, toIdx) =>
    set((state) => {
      if (
        fromIdx === toIdx ||
        fromIdx < 0 ||
        toIdx < 0 ||
        fromIdx >= state.files.length ||
        toIdx >= state.files.length
      ) {
        return state;
      }
      const next = [...state.files];
      const [moved] = next.splice(fromIdx, 1);
      next.splice(toIdx, 0, moved);
      return { files: next };
    }),

  setActiveModal: (modal) => set({ activeModal: modal }),
  setJobProgress: (payload) => set({ jobProgress: payload }),
  setJobError: (err) => set({ jobError: err }),
  setActionPrefs: (patch) =>
    set((state) => ({ actionPrefs: { ...state.actionPrefs, ...patch } })),
  setDownloadProgress: (payload) => set({ downloadProgress: payload }),
  setAlwaysOnTopLocal: (pinned) =>
    set((state) => ({
      settings: { ...state.settings, alwaysOnTop: pinned },
    })),
  setOcrResult: (payload) =>
    set({
      ocrResult: payload,
      activeModal: payload ? 'ocr' : null,
    }),
  dismissResult: () => set({ jobResult: null, jobError: null }),

  hydrateInitial: async () => {
    try {
      const [settings, stats, pending, changelog] = await Promise.all([
        invoke<AppSettings>('get_settings'),
        invoke<AppStats>('get_stats'),
        invoke<string[]>('take_pending_files'),
        invoke<[string, string]>('get_changelog'),
      ]);
      set({
        settings,
        stats,
        appVersion: changelog[0],
        changelogText: changelog[1],
      });
      if (pending.length > 0) {
        get().addFilePaths(pending);
      }
    } catch {
      // Ignore startup errors in non-Tauri preview
    }
    void get().checkForUpdates(true);
  },

  refreshStats: async () => {
    try {
      const stats = await invoke<AppStats>('get_stats');
      set({ stats });
    } catch {
      // ignore
    }
  },

  dismissDonationBanner: async () => {
    try {
      await invoke('dismiss_donation_banner');
      set((state) => ({
        stats: { ...state.stats, donation_prompt_dismissed: true },
      }));
    } catch {
      // ignore
    }
  },

  toggleAlwaysOnTop: async () => {
    const next = !get().settings.alwaysOnTop;
    try {
      await invoke('set_always_on_top', { pinned: next });
      set((state) => ({
        settings: { ...state.settings, alwaysOnTop: next },
      }));
    } catch {
      // ignore
    }
  },

  saveSettings: async (next) => {
    const saved = await invoke<AppSettings>('save_settings', { settings: next });
    set({ settings: saved });
  },

  checkForUpdates: async (silent = false) => {
    try {
      const info = await invoke<UpdateInfo>('check_for_updates', { silent });
      if (info.available) {
        set({ updateInfo: info });
      }
      return info;
    } catch (e) {
      if (!silent) {
        throw e;
      }
      return null;
    }
  },

  loadChangelog: async () => {
    try {
      const [ver, text] = await invoke<[string, string]>('get_changelog');
      set({ appVersion: ver, changelogText: text, activeModal: 'changelog' });
    } catch {
      set({ activeModal: 'changelog' });
    }
  },

  loadOcrCapabilities: async () => {
    try {
      const caps = await invoke<OcrCapabilities>('get_ocr_capabilities');
      set({ ocrCapabilities: caps });
    } catch {
      // ignore
    }
  },

  runWithDependencies: async (tools, runner) => {
    const uniqueTools = Array.from(new Set(tools));

    const executeJob = async () => {
      set({
        jobRunning: true,
        jobCancelling: false,
        jobProgress: null,
        jobResult: null,
        jobError: null,
      });
      try {
        const result = await runner();
        set({ jobRunning: false, jobCancelling: false, jobResult: result });
        await get().refreshStats();
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        set({ jobRunning: false, jobCancelling: false, jobError: msg });
      }
    };

    if (uniqueTools.length === 0) {
      await executeJob();
      return;
    }

    try {
      const status = await invoke<Record<string, boolean>>('check_dependencies', {
        tools: uniqueTools,
      });
      const missing = uniqueTools.filter((t) => !status[t]);

      if (missing.length === 0) {
        await executeJob();
        return;
      }

      const downloadAllAndRun = async () => {
        for (const tool of missing) {
          set({
            dependencyFlow: {
              tools: missing,
              currentTool: tool,
              pendingRun: downloadAllAndRun,
            },
            downloadProgress: { tool, downloadedBytes: 0, totalBytes: 0, stage: 'downloading' },
            downloadError: null,
          });
          await invoke('download_dependency', { tool });
        }
        set({ dependencyFlow: null, downloadProgress: null, downloadError: null });
        await executeJob();
      };

      try {
        await downloadAllAndRun();
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        if (msg.toLowerCase().includes('отменен')) {
          set({ dependencyFlow: null, downloadProgress: null, downloadError: null });
        } else {
          set({ downloadError: msg });
        }
      }
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      set({ jobError: msg });
    }
  },

  retryDependencyDownload: async () => {
    const flow = get().dependencyFlow;
    if (!flow) return;
    set({ downloadError: null });
    try {
      await flow.pendingRun();
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      if (msg.toLowerCase().includes('отменен')) {
        set({ dependencyFlow: null, downloadProgress: null, downloadError: null });
      } else {
        set({ downloadError: msg });
      }
    }
  },

  cancelDependencyDownload: async () => {
    try {
      await invoke('cancel_dependency_download');
    } finally {
      set({ dependencyFlow: null, downloadProgress: null, downloadError: null });
    }
  },

  cancelCurrentJob: async () => {
    set({ jobCancelling: true });
    try {
      await invoke('cancel_current_job');
    } catch {
      // ignore
    }
  },

  runOcrOnSingleImage: async (path, lang) => {
    const file = createQueuedFile(path);
    const needsFfmpeg = file.ext === 'heic' || file.ext === 'heif';
    const tools: DependencyTool[] = needsFfmpeg ? ['ffmpeg'] : [];

    const execute = async () => {
      set({ jobRunning: true, jobCancelling: false, jobError: null });
      try {
        const text = await invoke<string>('run_ocr_image', {
          path,
          lang: lang ?? null,
        });
        await get().loadOcrCapabilities();
        set({
          jobRunning: false,
          ocrResult: {
            text,
            language: lang ?? 'auto',
            copiedToClipboard: text.trim().length > 0,
            sourceLabel: file.name,
            sourcePath: path,
          },
          activeModal: 'ocr',
        });
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        set({ jobRunning: false, jobError: msg });
      }
    };

    if (tools.length === 0) {
      await execute();
      return;
    }

    try {
      const status = await invoke<Record<string, boolean>>('check_dependencies', { tools });
      if (status.ffmpeg) {
        await execute();
        return;
      }

      const downloadAndRun = async () => {
        set({
          dependencyFlow: { tools, currentTool: 'ffmpeg', pendingRun: downloadAndRun },
          downloadProgress: { tool: 'ffmpeg', downloadedBytes: 0, totalBytes: 0, stage: 'downloading' },
          downloadError: null,
        });
        await invoke('download_dependency', { tool: 'ffmpeg' });
        set({ dependencyFlow: null, downloadProgress: null, downloadError: null });
        await execute();
      };

      try {
        await downloadAndRun();
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        if (msg.toLowerCase().includes('отменен')) {
          set({ dependencyFlow: null, downloadProgress: null, downloadError: null });
        } else {
          set({ downloadError: msg });
        }
      }
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      set({ jobError: msg });
    }
  },

  rerunScreenOcr: async (lang) => {
    try {
      const payload = await invoke<OcrResultPayload>('rerun_last_screen_ocr', {
        lang: lang ?? null,
      });
      set({ ocrResult: payload, activeModal: 'ocr' });
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      set({ jobError: msg, activeModal: null });
    }
  },
}));
