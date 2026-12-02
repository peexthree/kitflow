import { DownloadCloudIcon, StatusErrorIcon } from './icons/KitIcons';
import { useEffect, useRef } from 'react';
import { TRANSLATIONS } from '../i18n/translations';
import { useAppStore } from '../store/useAppStore';

const TOOL_LABELS = {
  ffmpeg: { name: 'FFmpeg', size: '~120 МБ' },
  ghostscript: { name: 'Ghostscript', size: '~19 МБ' },
  onnx_bg: { name: 'IS-Net AI + ONNX Runtime', size: '~180 МБ' },
};

export function DependencyModal() {
  const flow = useAppStore((s) => s.dependencyFlow);
  const progress = useAppStore((s) => s.downloadProgress);
  const error = useAppStore((s) => s.downloadError);
  const lang = useAppStore((s) => s.settings.language);
  const cancelDownload = useAppStore((s) => s.cancelDependencyDownload);
  const retryDownload = useAppStore((s) => s.retryDependencyDownload);

  const dialogRef = useRef<HTMLDialogElement | null>(null);
  const t = TRANSLATIONS[lang];

  useEffect(() => {
    const dlg = dialogRef.current;
    if (!dlg) return;
    if (flow && !dlg.open) {
      dlg.showModal();
    } else if (!flow && dlg.open) {
      dlg.close();
    }
  }, [flow]);

  if (!flow) {
    return <dialog ref={dialogRef} aria-labelledby="dep-title" />;
  }

  const meta = TOOL_LABELS[flow.currentTool];
  const downloadedMb = ((progress?.downloadedBytes ?? 0) / (1024 * 1024)).toFixed(1);
  const totalMb =
    progress && progress.totalBytes > 0
      ? (progress.totalBytes / (1024 * 1024)).toFixed(1)
      : null;
  const pct =
    progress && progress.totalBytes > 0
      ? Math.min(100, Math.round((progress.downloadedBytes / progress.totalBytes) * 100))
      : undefined;

  return (
    <dialog
      ref={dialogRef}
      aria-labelledby="dep-title"
      onCancel={(e) => {
        e.preventDefault();
        void cancelDownload();
      }}
      className="w-[340px]"
    >
      <div className="space-y-4 p-4">
        <div className="flex items-start gap-3">
          <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-cyan-500/15 text-cyan-400">
            <DownloadCloudIcon size={20} loading={!error} />
          </div>
          <div>
            <h1 id="dep-title" className="text-sm font-semibold text-zinc-100">
              {t.depTitle}
            </h1>
            <p className="mt-1 text-xs leading-relaxed text-zinc-400">
              {t.depDesc(meta.name, totalMb ? `${totalMb} МБ` : meta.size)}
            </p>
          </div>
        </div>

        {error ? (
          <div className="rounded-xl border border-rose-500/35 bg-rose-500/10 p-2.5 text-xs text-rose-200">
            <p className="mb-1 flex items-center gap-1.5 font-semibold text-rose-300">
              <StatusErrorIcon size={16} />
              {t.depError}
            </p>
            <p className="break-words text-[11px]">{error}</p>
          </div>
        ) : (
          <div className="space-y-1.5">
            <progress max={100} value={pct} aria-label={meta.name} />
            <div className="flex justify-between text-[11px] text-zinc-400">
              <span>
                {progress?.stage === 'verifying'
                  ? t.depVerifying
                  : progress?.stage === 'extracting'
                    ? t.depExtracting
                    : totalMb
                      ? `${downloadedMb} / ${totalMb} МБ`
                      : `${downloadedMb} МБ`}
              </span>
              {pct !== undefined && <span className="font-mono">{pct}%</span>}
            </div>
          </div>
        )}

        <div className="flex justify-end gap-2">
          <button
            type="button"
            onClick={() => void cancelDownload()}
            className="rounded-xl bg-white/8 px-3.5 py-2 text-xs font-semibold text-zinc-200 hover:bg-white/14"
          >
            {t.cancel}
          </button>
          {error && (
            <button
              type="button"
              onClick={() => void retryDownload()}
              className="rounded-xl bg-cyan-500 px-3.5 py-2 text-xs font-semibold text-slate-950 hover:brightness-110"
            >
              {t.retry}
            </button>
          )}
        </div>
      </div>
    </dialog>
  );
}
