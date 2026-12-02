import { invoke } from '@tauri-apps/api/core';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import {
  CheckIcon,
  CopyIcon,
  ExternalLinkIcon,
  ScreenOcrIcon,
  WarningTriangleIcon,
  WinCloseIcon,
} from './icons/KitIcons';
import { useEffect, useRef, useState } from 'react';
import { TRANSLATIONS } from '../i18n/translations';
import { useAppStore } from '../store/useAppStore';

export function OcrResultModal() {
  const activeModal = useAppStore((s) => s.activeModal);
  const setActiveModal = useAppStore((s) => s.setActiveModal);
  const ocrResult = useAppStore((s) => s.ocrResult);
  const ocrCapabilities = useAppStore((s) => s.ocrCapabilities);
  const loadOcrCapabilities = useAppStore((s) => s.loadOcrCapabilities);
  const runOcrOnSingleImage = useAppStore((s) => s.runOcrOnSingleImage);
  const rerunScreenOcr = useAppStore((s) => s.rerunScreenOcr);
  const lang = useAppStore((s) => s.settings.language);
  const t = TRANSLATIONS[lang];

  const dialogRef = useRef<HTMLDialogElement | null>(null);
  const [text, setText] = useState('');
  const [copied, setCopied] = useState(false);

  const isOpen = activeModal === 'ocr' && ocrResult !== null;

  useEffect(() => {
    if (isOpen && ocrResult) {
      setText(ocrResult.text);
      setCopied(ocrResult.copiedToClipboard);
      void loadOcrCapabilities();
    }
  }, [isOpen, ocrResult, loadOcrCapabilities]);

  useEffect(() => {
    const dlg = dialogRef.current;
    if (!dlg) return;
    if (isOpen && !dlg.open) {
      dlg.showModal();
    } else if (!isOpen && dlg.open) {
      dlg.close();
    }
  }, [isOpen]);

  const handleCopy = async () => {
    try {
      await writeText(text);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      // ignore
    }
  };

  return (
    <dialog
      ref={dialogRef}
      aria-labelledby="ocr-title"
      onClose={() => setActiveModal(null)}
      className="w-[356px]"
    >
      <div className="space-y-3 p-4 text-xs">
        <div className="flex items-center justify-between gap-2">
          <div className="min-w-0">
            <h1 id="ocr-title" className="flex items-center gap-1.5 text-sm font-semibold text-zinc-100">
              <ScreenOcrIcon size={16} className="shrink-0 text-cyan-400" />
              {t.ocrPreviewTitle}
            </h1>
            {ocrResult && (
              <p className="mt-0.5 truncate text-[10px] text-zinc-400">
                {ocrResult.sourceLabel} · {ocrResult.language}
              </p>
            )}
          </div>
          <div className="flex items-center gap-1">
            {ocrCapabilities && ocrCapabilities.languages.length > 0 && (
              <select
                value={ocrResult?.language ?? 'auto'}
                onChange={(e) => {
                  const chosen = e.target.value;
                  const targetLang = chosen === 'auto' ? undefined : chosen;
                  if (ocrResult?.sourcePath) {
                    void runOcrOnSingleImage(ocrResult.sourcePath, targetLang);
                  } else {
                    void rerunScreenOcr(targetLang);
                  }
                }}
                aria-label="OCR language"
                className="max-w-[104px] rounded-lg border border-white/10 bg-[#101319] px-1.5 py-1 text-[10px] text-zinc-200 outline-none focus:border-cyan-400"
              >
                <option value="auto">Auto</option>
                {ocrCapabilities.languages.map((l) => (
                  <option key={l.tag} value={l.tag}>
                    {l.tag}
                  </option>
                ))}
              </select>
            )}
            <button
              type="button"
              onClick={() => dialogRef.current?.close()}
              aria-label={t.close}
              className="group rounded-lg p-1 text-zinc-400 hover:bg-white/10 hover:text-zinc-100"
            >
              <WinCloseIcon size={15} />
            </button>
          </div>
        </div>

        {ocrCapabilities && !ocrCapabilities.hasRussian && (
          <div className="space-y-1.5 rounded-xl border border-amber-500/30 bg-amber-500/10 p-2.5 text-[11px] text-amber-200">
            <p className="flex items-start gap-1.5">
              <WarningTriangleIcon size={14} className="mt-0.5 shrink-0 text-amber-400" />
              <span>{t.ocrMissingRu}</span>
            </p>
            <button
              type="button"
              onClick={() =>
                void invoke('open_external_target', { target: 'ms-settings:regionlanguage' })
              }
              className="group inline-flex items-center gap-1 rounded bg-amber-400/20 px-2 py-1 text-[10px] font-semibold text-amber-100 hover:bg-amber-400/30"
            >
              {t.openWinLangSettings}
              <ExternalLinkIcon size={12} />
            </button>
          </div>
        )}

        <textarea
          value={text}
          onChange={(e) => setText(e.target.value)}
          placeholder={t.ocrEmpty}
          rows={7}
          className="scroller w-full resize-y rounded-xl border border-white/10 bg-black/35 p-2.5 text-xs leading-relaxed text-zinc-100 outline-none focus:border-cyan-400"
        />

        <div className="flex items-center justify-between gap-2">
          <span className="text-[11px] text-emerald-300">
            {copied ? t.ocrCopied : ''}
          </span>
          <button
            type="button"
            onClick={handleCopy}
            className="group inline-flex items-center gap-1.5 rounded-xl bg-cyan-500 px-3.5 py-2 font-semibold text-slate-950 hover:brightness-110"
          >
            {copied ? <CheckIcon size={14} active /> : <CopyIcon size={14} />}
            {t.copyText}
          </button>
        </div>
      </div>
    </dialog>
  );
}
