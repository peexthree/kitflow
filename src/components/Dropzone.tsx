import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import {
  ArrowDownIcon,
  ArrowUpIcon,
  DropzoneHeroIcon,
  FileImageIcon,
  FilePdfIcon,
  FileVideoIcon,
  FolderOpenIcon,
  GripHandleIcon,
  PlusIcon,
  TrashIcon,
  WinCloseIcon,
} from './icons/KitIcons';
import { FileTextIcon } from 'lucide-react';
import { useCallback, useEffect, useRef, useState } from 'react';
import { TRANSLATIONS } from '../i18n/translations';
import { useAppStore } from '../store/useAppStore';
import type { QueuedFile } from '../types/ipc';

function FileKindIcon({ kind }: { kind: QueuedFile['kind'] }) {
  if (kind === 'pdf') return <FilePdfIcon size={16} className="shrink-0 text-rose-400" />;
  if (kind === 'image') return <FileImageIcon size={16} className="shrink-0 text-cyan-400" />;
  if (kind === 'video') return <FileVideoIcon size={16} className="shrink-0 text-indigo-400" />;
  if (kind === 'office') return <FileTextIcon size={16} className="shrink-0 text-sky-400" />;
  return <FilePdfIcon size={16} className="shrink-0 text-zinc-400" />;
}

export function Dropzone() {
  const files = useAppStore((s) => s.files);
  const lang = useAppStore((s) => s.settings.language);
  const jobRunning = useAppStore((s) => s.jobRunning);
  const addFilePaths = useAppStore((s) => s.addFilePaths);
  const removeFile = useAppStore((s) => s.removeFile);
  const clearFiles = useAppStore((s) => s.clearFiles);
  const reorderFile = useAppStore((s) => s.reorderFile);

  const t = TRANSLATIONS[lang];
  const [isDragHover, setIsDragHover] = useState(false);
  const [draggingIdx, setDraggingIdx] = useState<number | null>(null);
  const [liveMsg, setLiveMsg] = useState('');

  const listRef = useRef<HTMLUListElement | null>(null);
  const dragStateRef = useRef<{
    pointerId: number;
    fromIdx: number;
    targetIdx: number;
    startY: number;
    startScrollTop: number;
    itemEl: HTMLLIElement;
    handleEl: HTMLButtonElement;
  } | null>(null);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void getCurrentWebview()
      .onDragDropEvent((event) => {
        if (event.payload.type === 'enter' || event.payload.type === 'over') {
          setIsDragHover(true);
        } else if (event.payload.type === 'leave') {
          setIsDragHover(false);
        } else if (event.payload.type === 'drop') {
          setIsDragHover(false);
          const droppedPaths = event.payload.paths;
          if (!useAppStore.getState().jobRunning && droppedPaths.length > 0) {
            void invoke<string[]>('expand_dropped_paths', { paths: droppedPaths })
              .then((expanded) => addFilePaths(expanded.length > 0 ? expanded : droppedPaths))
              .catch(() => addFilePaths(droppedPaths));
          }
        }
      })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {
        // Not running inside Tauri webview
      });
    return () => {
      if (unlisten) unlisten();
    };
  }, [addFilePaths]);

  const handleBrowse = async () => {
    if (jobRunning) return;
    try {
      const selected = await open({
        multiple: true,
        directory: false,
        filters: [
          {
            name: 'Media & PDF',
            extensions: [
              'pdf',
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
              'mp4',
              'mov',
              'mkv',
              'avi',
              'webm',
              'm4v',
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
            ],
          },
          { name: 'All Files', extensions: ['*'] },
        ],
      });
      if (Array.isArray(selected)) {
        addFilePaths(selected);
      } else if (typeof selected === 'string') {
        addFilePaths([selected]);
      }
    } catch {
      // cancelled
    }
  };

  const clearDragMarkers = useCallback(() => {
    const listEl = listRef.current;
    if (listEl) {
      listEl.removeAttribute('data-drop');
      listEl.style.removeProperty('--drop-x');
      listEl.style.removeProperty('--drop-y');
      listEl.style.removeProperty('--drop-w');
    }
    document.documentElement.classList.remove('is-dragging-list');
    if (dragStateRef.current) {
      dragStateRef.current.itemEl.style.translate = '';
    }
    dragStateRef.current = null;
    setDraggingIdx(null);
  }, []);

  const updateDropMarker = useCallback((clientY: number) => {
    const ds = dragStateRef.current;
    const listEl = listRef.current;
    if (!ds || !listEl) return;

    const listRect = listEl.getBoundingClientRect();
    const clampedY = Math.max(listRect.top, Math.min(listRect.bottom, clientY));
    const items = Array.from(listEl.children) as HTMLLIElement[];
    if (items.length === 0) return;

    let dropBeforeIdx = items.length;
    for (let i = 0; i < items.length; i++) {
      const el = items[i];
      const midY = listRect.top + (el.offsetTop - listEl.scrollTop) + el.offsetHeight / 2;
      if (clampedY < midY) {
        dropBeforeIdx = i;
        break;
      }
    }

    ds.targetIdx = dropBeforeIdx > ds.fromIdx ? dropBeforeIdx - 1 : dropBeforeIdx;

    if (dropBeforeIdx === ds.fromIdx || dropBeforeIdx === ds.fromIdx + 1) {
      listEl.removeAttribute('data-drop');
      return;
    }

    let markerY: number;
    if (dropBeforeIdx < items.length) {
      markerY = items[dropBeforeIdx].getBoundingClientRect().top - 2;
    } else {
      markerY = items[items.length - 1].getBoundingClientRect().bottom + 2;
    }

    listEl.setAttribute('data-drop', 'true');
    listEl.style.setProperty('--drop-x', `${listRect.left + 8}px`);
    listEl.style.setProperty('--drop-y', `${markerY}px`);
    listEl.style.setProperty('--drop-w', `${Math.max(40, listRect.width - 16)}px`);
  }, []);

  useEffect(() => {
    const onPointerMove = (e: PointerEvent) => {
      const ds = dragStateRef.current;
      const listEl = listRef.current;
      if (!ds || !listEl || e.pointerId !== ds.pointerId) return;
      const deltaY = e.clientY - ds.startY + (listEl.scrollTop - ds.startScrollTop);
      ds.itemEl.style.translate = `0px ${deltaY}px`;
      updateDropMarker(e.clientY);
    };

    const onPointerUp = (e: PointerEvent) => {
      const ds = dragStateRef.current;
      if (!ds || e.pointerId !== ds.pointerId) return;
      const { fromIdx, targetIdx } = ds;
      clearDragMarkers();
      if (fromIdx !== targetIdx) {
        reorderFile(fromIdx, targetIdx);
        setLiveMsg(`${files[fromIdx]?.name ?? ''} -> ${targetIdx + 1}`);
      }
    };

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && dragStateRef.current) {
        e.preventDefault();
        clearDragMarkers();
        setLiveMsg('Reorder cancelled');
      }
    };

    document.addEventListener('pointermove', onPointerMove);
    document.addEventListener('pointerup', onPointerUp);
    document.addEventListener('pointercancel', onPointerUp);
    document.addEventListener('keydown', onKeyDown);
    return () => {
      document.removeEventListener('pointermove', onPointerMove);
      document.removeEventListener('pointerup', onPointerUp);
      document.removeEventListener('pointercancel', onPointerUp);
      document.removeEventListener('keydown', onKeyDown);
    };
  }, [clearDragMarkers, files, reorderFile, updateDropMarker]);

  const startHandleDrag = (e: React.PointerEvent<HTMLButtonElement>, idx: number) => {
    if (e.button !== 0 || jobRunning || files.length < 2) return;
    const itemEl = e.currentTarget.closest('li') as HTMLLIElement | null;
    const listEl = listRef.current;
    if (!itemEl || !listEl) return;

    e.preventDefault();
    e.currentTarget.setPointerCapture(e.pointerId);
    document.documentElement.classList.add('is-dragging-list');

    dragStateRef.current = {
      pointerId: e.pointerId,
      fromIdx: idx,
      targetIdx: idx,
      startY: e.clientY,
      startScrollTop: listEl.scrollTop,
      itemEl,
      handleEl: e.currentTarget,
    };
    setDraggingIdx(idx);
  };

  const handleKeyboardReorder = (idx: number, dir: -1 | 1, name: string) => {
    const next = idx + dir;
    if (next < 0 || next >= files.length) return;
    reorderFile(idx, next);
    setLiveMsg(`${name}: ${next + 1}`);
  };

  if (files.length === 0) {
    return (
      <div
        className={`flex flex-col items-center justify-center rounded-2xl border-2 border-dashed px-5 py-8 text-center transition-colors ${
          isDragHover
            ? 'border-cyan-400 bg-cyan-500/10'
            : 'border-white/12 bg-white/[0.02] hover:border-white/25'
        }`}
      >
        <div
          className={`mb-2.5 flex h-14 w-14 items-center justify-center rounded-2xl transition-transform ${
            isDragHover
              ? 'scale-110 bg-cyan-500/15 text-cyan-300'
              : 'bg-white/[0.04] text-cyan-400'
          }`}
        >
          <DropzoneHeroIcon size={44} dragHover={isDragHover} />
        </div>
        <p className="text-sm font-medium text-zinc-100">{t.dropHere}</p>
        <p className="mt-1 text-xs text-zinc-400">{t.dropHint}</p>
        <p className="mt-1 text-[10px] text-zinc-500">{t.pasteHint}</p>
        <button
          type="button"
          onClick={handleBrowse}
          className="group mt-4 inline-flex items-center gap-1.5 rounded-xl bg-white/10 px-3.5 py-2 text-xs font-medium text-zinc-100 transition hover:bg-white/15 active:scale-[0.98]"
        >
          <FolderOpenIcon size={14} className="text-cyan-400" />
          {t.pickFiles}
        </button>
      </div>
    );
  }

  return (
    <div
      className={`rounded-2xl border p-2.5 transition-colors ${
        isDragHover
          ? 'border-cyan-400 bg-cyan-500/10'
          : 'border-white/10 bg-white/[0.025]'
      }`}
    >
      <div className="mb-2 flex items-center justify-between px-1">
        <span className="text-xs font-semibold text-zinc-300">{t.filesCount(files.length)}</span>
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            disabled={jobRunning}
            onClick={handleBrowse}
            className="group inline-flex items-center gap-1 rounded-lg bg-white/8 px-2 py-1 text-[11px] font-medium text-zinc-200 transition hover:bg-white/14 disabled:opacity-40"
          >
            <PlusIcon size={12} />
            {t.addMore}
          </button>
          <button
            type="button"
            disabled={jobRunning}
            onClick={clearFiles}
            className="group inline-flex items-center gap-1 rounded-lg bg-white/6 px-2 py-1 text-[11px] font-medium text-zinc-400 transition hover:bg-rose-500/15 hover:text-rose-300 disabled:opacity-40"
          >
            <TrashIcon size={12} />
            {t.clearList}
          </button>
        </div>
      </div>

      <ul
        ref={listRef}
        className="reorder-list scroller max-h-36 space-y-1 overflow-y-auto px-0.5 py-0.5"
      >
        {files.map((file, idx) => (
          <li
            key={file.id}
            data-dragging={draggingIdx === idx ? 'true' : undefined}
            className="reorder-item grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-1.5 rounded-xl bg-white/[0.04] px-2 py-1.5 text-xs hover:bg-white/[0.07]"
          >
            <div className="flex items-center gap-1">
              {files.length > 1 && (
                <button
                  type="button"
                  disabled={jobRunning}
                  onPointerDown={(e) => startHandleDrag(e, idx)}
                  onKeyDown={(e) => {
                    if (e.key === 'ArrowUp') {
                      e.preventDefault();
                      handleKeyboardReorder(idx, -1, file.name);
                    } else if (e.key === 'ArrowDown') {
                      e.preventDefault();
                      handleKeyboardReorder(idx, 1, file.name);
                    }
                  }}
                  aria-label={`${file.name} — ${t.reorderHint}`}
                  className="drag-handle group rounded p-0.5 text-zinc-500 hover:bg-white/10 hover:text-zinc-200 disabled:opacity-30"
                >
                  <GripHandleIcon size={14} active={draggingIdx === idx} />
                </button>
              )}
              <FileKindIcon kind={file.kind} />
            </div>

            <div className="min-w-0">
              <p className="truncate font-medium text-zinc-200" title={file.path}>
                {file.name}
              </p>
            </div>

            <div className="flex items-center gap-0.5">
              {files.length > 1 && (
                <>
                  <button
                    type="button"
                    disabled={jobRunning || idx === 0}
                    onClick={() => handleKeyboardReorder(idx, -1, file.name)}
                    aria-label={t.moveUp}
                    className="group rounded p-0.5 text-zinc-500 hover:bg-white/10 hover:text-zinc-200 disabled:opacity-25"
                  >
                    <ArrowUpIcon size={12} />
                  </button>
                  <button
                    type="button"
                    disabled={jobRunning || idx === files.length - 1}
                    onClick={() => handleKeyboardReorder(idx, 1, file.name)}
                    aria-label={t.moveDown}
                    className="group rounded p-0.5 text-zinc-500 hover:bg-white/10 hover:text-zinc-200 disabled:opacity-25"
                  >
                    <ArrowDownIcon size={12} />
                  </button>
                </>
              )}
              <button
                type="button"
                disabled={jobRunning}
                onClick={() => removeFile(file.id)}
                aria-label={t.removeFile}
                className="group rounded p-0.5 text-zinc-500 hover:bg-rose-500/20 hover:text-rose-300 disabled:opacity-30"
              >
                <WinCloseIcon size={13} />
              </button>
            </div>
          </li>
        ))}
      </ul>

      <div className="sr-only" aria-live="polite">
        {liveMsg}
      </div>
    </div>
  );
}
