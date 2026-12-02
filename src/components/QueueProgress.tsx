import { invoke } from '@tauri-apps/api/core';
import {
  ClipboardFilesIcon,
  FolderOpenIcon,
  StatusErrorIcon,
  StatusSuccessIcon,
  WarningCircleIcon,
} from './icons/KitIcons';
import { useEffect, useRef, useState } from 'react';
import { TRANSLATIONS } from '../i18n/translations';
import { useAppStore } from '../store/useAppStore';

function formatMb(bytes: number): string {
  return (bytes / (1024 * 1024)).toFixed(1);
}

export function QueueProgress() {
  const jobRunning = useAppStore((s) => s.jobRunning);
  const jobCancelling = useAppStore((s) => s.jobCancelling);
  const jobProgress = useAppStore((s) => s.jobProgress);
  const jobResult = useAppStore((s) => s.jobResult);
  const jobError = useAppStore((s) => s.jobError);
  const lang = useAppStore((s) => s.settings.language);
  const cancelCurrentJob = useAppStore((s) => s.cancelCurrentJob);
  const dismissResult = useAppStore((s) => s.dismissResult);
  const clearFiles = useAppStore((s) => s.clearFiles);

  const t = TRANSLATIONS[lang];
  const [copiedNotice, setCopiedNotice] = useState(false);
  const copyTimerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (copyTimerRef.current !== null) {
        window.clearTimeout(copyTimerRef.current);
      }
    };
  }, []);

  if (jobRunning) {
    const cur = jobProgress?.current ?? 0;
    const total = jobProgress?.total ?? 1;
    const percent = jobProgress?.percent ?? 0;
    const fileName = jobProgress?.fileName ?? '';

    return (
      <div className="space-y-2.5 rounded-2xl border border-cyan-500/25 bg-[#161b24] p-3.5">
        <div className="flex items-center justify-between text-xs">
          <span className="font-semibold text-cyan-300">
            {total > 1 ? t.processedProgress(cur, total) : t.processing}
          </span>
          <span className="font-mono text-[11px] text-zinc-400">{percent}%</span>
        </div>

        <progress
          max={100}
          value={total > 0 && percent > 0 ? percent : undefined}
          aria-label={t.processing}
        />

        <div className="flex items-center justify-between gap-2">
          <p className="min-w-0 truncate text-xs text-zinc-400" title={fileName}>
            {fileName || '...'}
          </p>
          <button
            type="button"
            disabled={jobCancelling}
            onClick={() => void cancelCurrentJob()}
            className="shrink-0 rounded-lg bg-rose-500/15 px-3 py-1.5 text-xs font-semibold text-rose-300 transition hover:bg-rose-500/25 disabled:opacity-50"
          >
            {jobCancelling ? t.cancelling : t.cancel}
          </button>
        </div>
      </div>
    );
  }

  if (jobError) {
    return (
      <div className="space-y-2.5 rounded-2xl border border-rose-500/35 bg-rose-500/10 p-3.5 text-xs">
        <div className="flex items-start gap-2 text-rose-200">
          <StatusErrorIcon size={16} className="mt-0.5 shrink-0 text-rose-400" />
          <p className="break-words">{jobError}</p>
        </div>
        <button
          type="button"
          onClick={dismissResult}
          className="w-full rounded-lg bg-white/10 py-1.5 font-semibold text-zinc-100 hover:bg-white/15"
        >
          {t.doneButton}
        </button>
      </div>
    );
  }

  if (!jobResult) return null;

  const hasOutputs = jobResult.outputPaths.length > 0;
  const savedPct =
    jobResult.totalInputBytes > 0 && jobResult.bytesSaved > 0
      ? Math.round((jobResult.bytesSaved / jobResult.totalInputBytes) * 100)
      : 0;

  const handleReveal = () => {
    const first = jobResult.outputPaths[0];
    if (first) {
      void invoke('reveal_in_explorer', { path: first });
    }
  };

  const handleCopyClipboard = async () => {
    if (!hasOutputs) return;
    try {
      await invoke('copy_files_to_clipboard', { paths: jobResult.outputPaths });
      setCopiedNotice(true);
      if (copyTimerRef.current !== null) window.clearTimeout(copyTimerRef.current);
      copyTimerRef.current = window.setTimeout(() => setCopiedNotice(false), 2200);
    } catch {
      // ignore
    }
  };

  const isCancelled = jobResult.cancelled;

  return (
    <div
      role="status"
      aria-live="polite"
      className={`space-y-2.5 rounded-2xl border p-3.5 text-xs ${
        isCancelled
          ? 'border-amber-500/35 bg-amber-500/10'
          : 'border-emerald-500/35 bg-emerald-500/10'
      }`}
    >
      <div className="flex items-start gap-2">
        {isCancelled ? (
          <WarningCircleIcon size={16} className="mt-0.5 shrink-0 text-amber-400" />
        ) : (
          <StatusSuccessIcon size={16} className="mt-0.5 shrink-0 text-emerald-400" />
        )}
        <div className="min-w-0 flex-1">
          <p className={`font-semibold ${isCancelled ? 'text-amber-200' : 'text-emerald-200'}`}>
            {isCancelled ? t.cancelledTitle : t.doneTitle(jobResult.processedCount)}
          </p>
          {hasOutputs && (
            <p className="mt-0.5 text-[11px] text-emerald-300/90">
              {jobResult.bytesSaved > 1024 && savedPct > 0
                ? t.savedSummary(
                    formatMb(jobResult.totalInputBytes),
                    formatMb(jobResult.totalOutputBytes),
                    savedPct,
                  )
                : t.noSizeReduction(formatMb(jobResult.totalOutputBytes))}
            </p>
          )}
          {jobResult.notice && (
            <p className="mt-1 text-[11px] text-amber-200/90">{jobResult.notice}</p>
          )}
        </div>
      </div>

      {jobResult.skippedFiles.length > 0 && (
        <div className="rounded-xl border border-amber-500/25 bg-black/25 p-2">
          <p className="mb-1 flex items-center gap-1 text-[11px] font-semibold text-amber-300">
            <WarningCircleIcon size={14} />
            {t.skippedTitle} ({jobResult.skippedFiles.length})
          </p>
          <ul className="scroller max-h-20 space-y-1 overflow-y-auto text-[11px] text-zinc-300">
            {jobResult.skippedFiles.map((s) => (
              <li key={s.path} className="truncate" title={`${s.fileName}: ${s.reason}`}>
                <span className="font-medium text-zinc-200">{s.fileName}:</span> {s.reason}
              </li>
            ))}
          </ul>
        </div>
      )}

      <div className="grid grid-cols-2 gap-1.5">
        {hasOutputs && (
          <>
            <button
              type="button"
              onClick={handleReveal}
              className="group inline-flex items-center justify-center gap-1 rounded-lg bg-white/10 px-2 py-2 text-[11px] font-semibold text-zinc-100 transition hover:bg-white/15"
            >
              <FolderOpenIcon size={14} className="text-emerald-300" />
              {t.revealInExplorer}
            </button>
            <button
              type="button"
              onClick={handleCopyClipboard}
              className="group inline-flex items-center justify-center gap-1 rounded-lg bg-white/10 px-2 py-2 text-[11px] font-semibold text-zinc-100 transition hover:bg-white/15"
            >
              <ClipboardFilesIcon size={14} active={copiedNotice} className="text-cyan-300" />
              {copiedNotice ? t.copied : t.copyFilesClipboard}
            </button>
          </>
        )}
        <button
          type="button"
          onClick={() => {
            dismissResult();
            clearFiles();
          }}
          className={`rounded-lg bg-emerald-500 py-2 text-[11px] font-semibold text-slate-950 transition hover:brightness-110 ${
            hasOutputs ? 'col-span-2' : 'col-span-2'
          }`}
        >
          {t.doneButton}
        </button>
      </div>
    </div>
  );
}
