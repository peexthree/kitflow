import { invoke } from '@tauri-apps/api/core';
import {
  AlertTriangle,
  Eraser,
  FileOutput,
  Film,
  ImageDown,
  Layers,
  Minimize2,
  Music,
  RefreshCw,
  ScanText,
  Scissors,
  ShieldCheck,
  Sparkles,
} from 'lucide-react';
import { useMemo, useState } from 'react';
import { TRANSLATIONS } from '../i18n/translations';
import { useAppStore } from '../store/useAppStore';
import type { JobResult } from '../types/ipc';
import { getAvailableActions } from '../utils/fileRouter';

function todayFormatted(): string {
  const now = new Date();
  const dd = String(now.getDate()).padStart(2, '0');
  const mm = String(now.getMonth() + 1).padStart(2, '0');
  const yyyy = now.getFullYear();
  return `${dd}.${mm}.${yyyy}`;
}

export function ActionPanel() {
  const files = useAppStore((s) => s.files);
  const lang = useAppStore((s) => s.settings.language);
  const jobRunning = useAppStore((s) => s.jobRunning);
  const runWithDependencies = useAppStore((s) => s.runWithDependencies);
  const runOcrOnSingleImage = useAppStore((s) => s.runOcrOnSingleImage);

  const t = TRANSLATIONS[lang];
  const { category, actions } = useMemo(() => getAvailableActions(files), [files]);

  const [expandedOption, setExpandedOption] = useState<
    null | 'pdf_compress' | 'pdf_watermark' | 'pdf_split' | 'convert_images' | 'video_compress'
  >(null);

  const [customVideoMb, setCustomVideoMb] = useState('15');
  const [watermarkText, setWatermarkText] = useState(() => t.watermarkDefault(todayFormatted()));
  const [flattenWatermark, setFlattenWatermark] = useState(true);
  const [imageFormat, setImageFormat] = useState<'jpg' | 'png' | 'webp'>('jpg');
  const [imageQuality, setImageQuality] = useState(90);

  if (files.length === 0 || jobRunning) return null;

  if (category === 'unsupported') {
    return (
      <div className="flex items-start gap-2.5 rounded-2xl border border-amber-500/30 bg-amber-500/10 p-3 text-xs text-amber-200">
        <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0 text-amber-400" />
        <p>{t.unsupportedMix}</p>
      </div>
    );
  }

  const paths = files.map((f) => f.path);

  const handleActionClick = (actionId: string, requiredTools: ('ffmpeg' | 'ghostscript' | 'onnx_bg')[]) => {
    switch (actionId) {
      case 'pdf_merge':
      case 'images_to_pdf':
        void runWithDependencies(requiredTools, () =>
          invoke<JobResult>('run_pdf_merge', { paths, outputDir: null }),
        );
        break;
      case 'bg_remove_png':
        void runWithDependencies(requiredTools, () =>
          invoke<JobResult>('run_bg_remove', { paths, whiteBg: false }),
        );
        break;
      case 'bg_remove_white':
        void runWithDependencies(requiredTools, () =>
          invoke<JobResult>('run_bg_remove', { paths, whiteBg: true }),
        );
        break;
      case 'strip_exif':
      case 'video_strip_metadata':
        void runWithDependencies(requiredTools, () =>
          invoke<JobResult>('run_strip_exif', { paths }),
        );
        break;
      case 'ocr_image':
        if (paths[0]) {
          void runOcrOnSingleImage(paths[0]);
        }
        break;
      case 'video_to_mp4':
        void runWithDependencies(requiredTools, () =>
          invoke<JobResult>('run_video_to_mp4', { paths }),
        );
        break;
      case 'video_to_mp3':
        void runWithDependencies(requiredTools, () =>
          invoke<JobResult>('run_video_to_mp3', { paths }),
        );
        break;
      case 'video_to_gif':
        if (paths[0]) {
          void runWithDependencies(requiredTools, () =>
            invoke<JobResult>('run_video_to_gif', { path: paths[0] }),
          );
        }
        break;
      case 'pdf_compress':
      case 'pdf_watermark':
      case 'pdf_split':
      case 'convert_images':
      case 'video_compress':
        setExpandedOption((prev) => (prev === actionId ? null : actionId));
        break;
    }
  };

  const renderActionButton = (actionId: string, requiredTools: ('ffmpeg' | 'ghostscript' | 'onnx_bg')[], primary?: boolean) => {
    const labelMap: Record<string, { label: string; icon: React.ReactNode }> = {
      pdf_compress: { label: t.pdfCompress, icon: <Minimize2 className="h-4 w-4" /> },
      pdf_watermark: { label: t.pdfWatermark, icon: <ShieldCheck className="h-4 w-4" /> },
      pdf_split: { label: t.pdfSplit, icon: <Scissors className="h-4 w-4" /> },
      pdf_merge: { label: t.pdfMerge, icon: <Layers className="h-4 w-4" /> },
      bg_remove_png: { label: t.bgRemovePng, icon: <Sparkles className="h-4 w-4" /> },
      bg_remove_white: { label: t.bgRemoveWhite, icon: <ImageDown className="h-4 w-4" /> },
      convert_images: { label: t.convertImages, icon: <RefreshCw className="h-4 w-4" /> },
      images_to_pdf: { label: t.imagesToPdf, icon: <FileOutput className="h-4 w-4" /> },
      strip_exif: { label: t.stripExif, icon: <Eraser className="h-4 w-4" /> },
      ocr_image: { label: t.ocrImage, icon: <ScanText className="h-4 w-4" /> },
      video_compress: { label: t.videoCompress, icon: <Minimize2 className="h-4 w-4" /> },
      video_to_mp4: { label: t.videoToMp4, icon: <Film className="h-4 w-4" /> },
      video_to_mp3: { label: t.videoToMp3, icon: <Music className="h-4 w-4" /> },
      video_to_gif: { label: t.videoToGif, icon: <ImageDown className="h-4 w-4" /> },
      video_strip_metadata: { label: t.videoStripMeta, icon: <Eraser className="h-4 w-4" /> },
    };
    const meta = labelMap[actionId];
    if (!meta) return null;

    const isExpanded = expandedOption === actionId;

    return (
      <button
        key={actionId}
        type="button"
        onClick={() => handleActionClick(actionId, requiredTools)}
        className={`flex items-center justify-start gap-2 rounded-xl px-3 py-2.5 text-left text-xs font-semibold transition active:scale-[0.98] ${
          isExpanded
            ? 'bg-cyan-500/25 text-cyan-200 ring-1 ring-cyan-400/60'
            : primary
              ? 'bg-gradient-to-r from-cyan-500 to-indigo-500 text-slate-950 shadow-md shadow-cyan-500/15 hover:brightness-110'
              : 'bg-white/[0.06] text-zinc-100 hover:bg-white/[0.11]'
        }`}
      >
        <span className={primary && !isExpanded ? 'text-slate-950' : 'text-cyan-400'}>
          {meta.icon}
        </span>
        <span className="truncate">{meta.label}</span>
      </button>
    );
  };

  return (
    <section aria-label={t.actionsTitle} className="space-y-2.5">
      <div className="grid grid-cols-2 gap-2">
        {actions.map((a) => renderActionButton(a.id, a.requiredTools, a.primary))}
      </div>

      {expandedOption === 'pdf_compress' && (
        <div className="rounded-xl border border-white/10 bg-[#181c24] p-2.5">
          <p className="mb-2 text-[11px] font-medium text-zinc-400">{t.targetLimit}</p>
          <div className="grid grid-cols-3 gap-1.5">
            {[2, 5, 10].map((mb) => (
              <button
                key={mb}
                type="button"
                onClick={() => {
                  setExpandedOption(null);
                  void runWithDependencies(['ghostscript'], () =>
                    invoke<JobResult>('run_pdf_compress', { paths, targetMb: mb }),
                  );
                }}
                className="rounded-lg bg-cyan-500/15 py-2 text-xs font-semibold text-cyan-300 transition hover:bg-cyan-500/25"
              >
                {mb} МБ
              </button>
            ))}
          </div>
        </div>
      )}

      {expandedOption === 'pdf_split' && (
        <div className="rounded-xl border border-white/10 bg-[#181c24] p-2.5">
          <div className="grid grid-cols-2 gap-2">
            <button
              type="button"
              onClick={() => {
                setExpandedOption(null);
                void runWithDependencies([], () =>
                  invoke<JobResult>('run_pdf_split', { path: paths[0], asImages: false }),
                );
              }}
              className="rounded-lg bg-white/10 py-2 text-xs font-semibold text-zinc-100 transition hover:bg-white/15"
            >
              {t.splitAsPdf}
            </button>
            <button
              type="button"
              onClick={() => {
                setExpandedOption(null);
                void runWithDependencies(['ghostscript'], () =>
                  invoke<JobResult>('run_pdf_split', { path: paths[0], asImages: true }),
                );
              }}
              className="rounded-lg bg-cyan-500/20 py-2 text-xs font-semibold text-cyan-200 transition hover:bg-cyan-500/30"
            >
              {t.splitAsPng}
            </button>
          </div>
        </div>
      )}

      {expandedOption === 'pdf_watermark' && (
        <div className="space-y-2 rounded-xl border border-white/10 bg-[#181c24] p-2.5">
          <label className="block">
            <span className="text-[11px] font-medium text-zinc-400">{t.watermarkLabel}</span>
            <input
              type="text"
              value={watermarkText}
              onChange={(e) => setWatermarkText(e.target.value)}
              className="mt-1 w-full rounded-lg border border-white/10 bg-black/30 px-2.5 py-1.5 text-xs text-zinc-100 outline-none focus:border-cyan-400"
            />
          </label>
          <label className="flex cursor-pointer items-start gap-2 text-xs text-zinc-300">
            <input
              type="checkbox"
              checked={flattenWatermark}
              onChange={(e) => setFlattenWatermark(e.target.checked)}
              className="mt-0.5"
            />
            <span>
              <span className="block font-medium text-zinc-200">{t.flattenPdf}</span>
              <span className="block text-[10px] text-zinc-400">{t.flattenHint}</span>
            </span>
          </label>
          <button
            type="button"
            onClick={() => {
              setExpandedOption(null);
              const deps = flattenWatermark ? (['ghostscript'] as const) : ([] as const);
              void runWithDependencies([...deps], () =>
                invoke<JobResult>('run_pdf_watermark', {
                  paths,
                  text: watermarkText,
                  flatten: flattenWatermark,
                }),
              );
            }}
            className="w-full rounded-lg bg-cyan-500 py-2 text-xs font-semibold text-slate-950 transition hover:brightness-110"
          >
            {t.runAction}
          </button>
        </div>
      )}

      {expandedOption === 'convert_images' && (
        <div className="space-y-2 rounded-xl border border-white/10 bg-[#181c24] p-2.5">
          <div className="flex items-center justify-between gap-2">
            <span className="text-[11px] font-medium text-zinc-400">{t.formatLabel}</span>
            <div className="flex gap-1">
              {(['jpg', 'png', 'webp'] as const).map((fmt) => (
                <button
                  key={fmt}
                  type="button"
                  onClick={() => setImageFormat(fmt)}
                  className={`rounded-lg px-2.5 py-1 text-xs font-semibold uppercase transition ${
                    imageFormat === fmt
                      ? 'bg-cyan-500 text-slate-950'
                      : 'bg-white/8 text-zinc-300 hover:bg-white/14'
                  }`}
                >
                  {fmt}
                </button>
              ))}
            </div>
          </div>
          {imageFormat !== 'png' && (
            <label className="block">
              <div className="mb-1 flex justify-between text-[11px] text-zinc-400">
                <span>{t.qualityLabel}</span>
                <span className="font-semibold text-cyan-300">{imageQuality}%</span>
              </div>
              <input
                type="range"
                min={30}
                max={100}
                value={imageQuality}
                onChange={(e) => setImageQuality(Number(e.target.value))}
                className="w-full"
              />
            </label>
          )}
          <button
            type="button"
            onClick={() => {
              const tools = files.some((f) => f.ext === 'heic' || f.ext === 'heif')
                ? (['ffmpeg'] as const)
                : ([] as const);
              setExpandedOption(null);
              void runWithDependencies([...tools], () =>
                invoke<JobResult>('run_convert_images', {
                  paths,
                  format: imageFormat,
                  quality: imageQuality,
                }),
              );
            }}
            className="w-full rounded-lg bg-cyan-500 py-2 text-xs font-semibold text-slate-950 transition hover:brightness-110"
          >
            {t.runAction}
          </button>
        </div>
      )}

      {expandedOption === 'video_compress' && (
        <div className="space-y-2 rounded-xl border border-white/10 bg-[#181c24] p-2.5">
          <p className="text-[11px] font-medium text-zinc-400">{t.targetLimit}</p>
          <div className="grid grid-cols-3 gap-1.5">
            {[
              { mb: 10, label: t.discordPreset },
              { mb: 25, label: t.mailPreset },
              { mb: 50, label: t.telegramPreset },
            ].map((p) => (
              <button
                key={p.mb}
                type="button"
                onClick={() => {
                  setExpandedOption(null);
                  void runWithDependencies(['ffmpeg'], () =>
                    invoke<JobResult>('run_video_compress', { paths, targetMb: p.mb }),
                  );
                }}
                className="rounded-lg bg-cyan-500/15 px-1.5 py-2 text-[11px] font-semibold text-cyan-300 transition hover:bg-cyan-500/25"
              >
                {p.label}
              </button>
            ))}
          </div>
          <div className="flex items-center gap-2">
            <input
              type="number"
              min={1}
              max={2000}
              step="1"
              value={customVideoMb}
              onChange={(e) => setCustomVideoMb(e.target.value)}
              aria-label={t.customMb}
              className="w-24 rounded-lg border border-white/10 bg-black/30 px-2.5 py-1.5 text-xs text-zinc-100 outline-none focus:border-cyan-400"
            />
            <span className="text-xs text-zinc-400">МБ</span>
            <button
              type="button"
              onClick={() => {
                const parsed = Number(customVideoMb);
                if (!Number.isFinite(parsed) || parsed <= 0) return;
                setExpandedOption(null);
                void runWithDependencies(['ffmpeg'], () =>
                  invoke<JobResult>('run_video_compress', { paths, targetMb: parsed }),
                );
              }}
              className="ml-auto rounded-lg bg-white/10 px-3 py-1.5 text-xs font-semibold text-zinc-100 hover:bg-white/15"
            >
              {t.runAction}
            </button>
          </div>
        </div>
      )}
    </section>
  );
}
