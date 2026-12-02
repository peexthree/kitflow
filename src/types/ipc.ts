export type DependencyTool = 'ffmpeg' | 'ghostscript' | 'onnx_bg';

export interface SkippedFile {
  path: string;
  fileName: string;
  reason: string;
}

export interface JobResult {
  outputPaths: string[];
  processedCount: number;
  totalCount: number;
  totalInputBytes: number;
  totalOutputBytes: number;
  bytesSaved: number;
  skippedFiles: SkippedFile[];
  cancelled: boolean;
  notice?: string;
}

export interface AppStats {
  files_processed: number;
  bytes_saved: number;
  donation_prompt_dismissed: boolean;
}

export type AppLanguage = 'ru' | 'en';

export interface AppSettings {
  language: AppLanguage;
  outputDir: string | null;
  hotkey: string;
  autostart: boolean;
  alwaysOnTop: boolean;
  useDirectMl: boolean;
  githubRepo: string;
  mirrorReleaseTag: string;
  isPortable: boolean;
}

export interface JobProgressPayload {
  current: number;
  total: number;
  percent: number;
  fileName: string;
  stage?: string;
}

export interface DownloadProgressPayload {
  tool: DependencyTool;
  downloadedBytes: number;
  totalBytes: number;
  stage?: string;
}

export interface FilesFromContextMenuPayload {
  paths: string[];
}

export interface OcrLanguageInfo {
  tag: string;
  displayName: string;
}

export interface OcrCapabilities {
  languages: OcrLanguageInfo[];
  hasRussian: boolean;
  hasEnglish: boolean;
}

export interface OcrResultPayload {
  text: string;
  language: string;
  copiedToClipboard: boolean;
  sourceLabel: string;
  sourcePath?: string;
}

export interface UpdateInfo {
  available: boolean;
  currentVersion: string;
  latestVersion: string;
  releaseNotes: string;
  downloadUrl: string | null;
  isPortable: boolean;
  releasePageUrl: string;
}

export interface QueuedFile {
  id: string;
  path: string;
  name: string;
  ext: string;
  kind: 'pdf' | 'image' | 'video' | 'office' | 'other';
  sizeBytes?: number;
}
