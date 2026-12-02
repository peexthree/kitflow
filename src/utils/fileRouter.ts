import type { DependencyTool, QueuedFile } from '../types/ipc';

export const PDF_EXTENSIONS = new Set(['pdf']);
export const IMAGE_EXTENSIONS = new Set([
  'jpg',
  'jpeg',
  'png',
  'webp',
  'heic',
  'heif',
  'avif',
  'bmp',
  'tif',
  'tiff',
]);
export const VIDEO_EXTENSIONS = new Set(['mp4', 'mov', 'mkv', 'avi', 'webm', 'm4v']);
export const OFFICE_EXTENSIONS = new Set([
  'doc',
  'docx',
  'rtf',
  'odt',
  'txt',
  'xls',
  'xlsx',
  'xlsm',
  'ods',
  'csv',
  'ppt',
  'pptx',
  'odp',
]);

export type FileCategory =
  | 'empty'
  | 'single_pdf'
  | 'multi_pdf'
  | 'images'
  | 'videos'
  | 'office'
  | 'mixed_pdf_images'
  | 'unsupported';

export type ActionId =
  | 'pdf_compress'
  | 'pdf_watermark'
  | 'pdf_split'
  | 'pdf_merge'
  | 'bg_remove_png'
  | 'bg_remove_white'
  | 'convert_images'
  | 'images_to_pdf'
  | 'strip_exif'
  | 'ocr_image'
  | 'video_compress'
  | 'video_to_mp4'
  | 'video_to_mp3'
  | 'video_to_gif'
  | 'video_mute'
  | 'video_trim'
  | 'video_strip_metadata'
  | 'office_to_pdf'
  | 'create_zip';

export interface AvailableAction {
  id: ActionId;
  requiredTools: DependencyTool[];
  primary?: boolean;
}

export function getExtension(filePath: string): string {
  const normalized = filePath.replace(/\\/g, '/');
  const base = normalized.split('/').pop() ?? '';
  const idx = base.lastIndexOf('.');
  if (idx <= 0 || idx === base.length - 1) return '';
  return base.slice(idx + 1).toLowerCase();
}

export function getFileName(filePath: string): string {
  const normalized = filePath.replace(/\\/g, '/');
  return normalized.split('/').pop() ?? filePath;
}

export function classifyExtension(ext: string): QueuedFile['kind'] {
  const lower = ext.toLowerCase();
  if (PDF_EXTENSIONS.has(lower)) return 'pdf';
  if (IMAGE_EXTENSIONS.has(lower)) return 'image';
  if (VIDEO_EXTENSIONS.has(lower)) return 'video';
  if (OFFICE_EXTENSIONS.has(lower)) return 'office';
  return 'other';
}

export function createQueuedFile(filePath: string, sizeBytes?: number): QueuedFile {
  const ext = getExtension(filePath);
  return {
    id: `${filePath}::${Math.random().toString(36).slice(2, 8)}`,
    path: filePath,
    name: getFileName(filePath),
    ext,
    kind: classifyExtension(ext),
    sizeBytes,
  };
}

export function detectFileCategory(files: QueuedFile[]): FileCategory {
  if (files.length === 0) return 'empty';

  let pdfCount = 0;
  let imageCount = 0;
  let videoCount = 0;
  let officeCount = 0;
  let otherCount = 0;

  for (const f of files) {
    if (f.kind === 'pdf') pdfCount++;
    else if (f.kind === 'image') imageCount++;
    else if (f.kind === 'video') videoCount++;
    else if (f.kind === 'office') officeCount++;
    else otherCount++;
  }

  if (otherCount > 0) return 'unsupported';
  if (videoCount > 0 && (pdfCount > 0 || imageCount > 0 || officeCount > 0)) return 'unsupported';
  if (officeCount > 0 && (pdfCount > 0 || imageCount > 0 || videoCount > 0)) return 'unsupported';

  if (pdfCount === 1 && imageCount === 0 && videoCount === 0 && officeCount === 0) return 'single_pdf';
  if (pdfCount > 1 && imageCount === 0 && videoCount === 0 && officeCount === 0) return 'multi_pdf';
  if (imageCount > 0 && pdfCount === 0 && videoCount === 0 && officeCount === 0) return 'images';
  if (videoCount > 0 && pdfCount === 0 && imageCount === 0 && officeCount === 0) return 'videos';
  if (officeCount > 0 && pdfCount === 0 && imageCount === 0 && videoCount === 0) return 'office';
  if (pdfCount > 0 && imageCount > 0 && videoCount === 0 && officeCount === 0) return 'mixed_pdf_images';

  return 'unsupported';
}

export function hasHeicFiles(files: QueuedFile[]): boolean {
  return files.some((f) => f.ext === 'heic' || f.ext === 'heif');
}

export function getAvailableActions(files: QueuedFile[]): {
  category: FileCategory;
  actions: AvailableAction[];
} {
  const category = detectFileCategory(files);
  const needsFfmpegForHeic: DependencyTool[] = hasHeicFiles(files) ? ['ffmpeg'] : [];

  switch (category) {
    case 'single_pdf':
      return {
        category,
        actions: [
          { id: 'pdf_compress', requiredTools: ['ghostscript'], primary: true },
          { id: 'pdf_watermark', requiredTools: ['ghostscript'] },
          { id: 'pdf_split', requiredTools: ['ghostscript'] },
          { id: 'create_zip', requiredTools: [] },
        ],
      };

    case 'multi_pdf':
      return {
        category,
        actions: [
          { id: 'pdf_merge', requiredTools: [], primary: true },
          { id: 'pdf_compress', requiredTools: ['ghostscript'] },
          { id: 'pdf_watermark', requiredTools: ['ghostscript'] },
          { id: 'create_zip', requiredTools: [] },
        ],
      };

    case 'images': {
      const actions: AvailableAction[] = [
        { id: 'bg_remove_png', requiredTools: ['onnx_bg', ...needsFfmpegForHeic], primary: true },
        { id: 'bg_remove_white', requiredTools: ['onnx_bg', ...needsFfmpegForHeic] },
        { id: 'convert_images', requiredTools: [...needsFfmpegForHeic] },
        { id: 'images_to_pdf', requiredTools: [...needsFfmpegForHeic] },
        { id: 'strip_exif', requiredTools: [...needsFfmpegForHeic] },
      ];
      if (files.length === 1) {
        actions.push({ id: 'ocr_image', requiredTools: [...needsFfmpegForHeic] });
      }
      actions.push({ id: 'create_zip', requiredTools: [] });
      return { category, actions };
    }

    case 'videos': {
      const actions: AvailableAction[] = [
        { id: 'video_compress', requiredTools: ['ffmpeg'], primary: true },
        { id: 'video_to_mp4', requiredTools: ['ffmpeg'] },
        { id: 'video_to_mp3', requiredTools: ['ffmpeg'] },
      ];
      if (files.length === 1) {
        actions.push({ id: 'video_to_gif', requiredTools: ['ffmpeg'] });
        actions.push({ id: 'video_trim', requiredTools: ['ffmpeg'] });
      }
      actions.push({ id: 'video_mute', requiredTools: ['ffmpeg'] });
      actions.push({ id: 'video_strip_metadata', requiredTools: ['ffmpeg'] });
      actions.push({ id: 'create_zip', requiredTools: [] });
      return { category, actions };
    }

    case 'office':
      return {
        category,
        actions: [
          { id: 'office_to_pdf', requiredTools: [], primary: true },
          { id: 'create_zip', requiredTools: [] },
        ],
      };

    case 'mixed_pdf_images':
      return {
        category,
        actions: [
          { id: 'pdf_merge', requiredTools: [...needsFfmpegForHeic], primary: true },
          { id: 'create_zip', requiredTools: [] },
        ],
      };

    default:
      return { category, actions: [] };
  }
}
