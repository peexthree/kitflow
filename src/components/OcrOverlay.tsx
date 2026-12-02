import { invoke } from '@tauri-apps/api/core';
import { emit } from '@tauri-apps/api/event';
import { useEffect, useRef, useState } from 'react';

interface SelectionRect {
  x1: number;
  y1: number;
  x2: number;
  y2: number;
}

export function OcrOverlay() {
  const [bgSrc, setBgSrc] = useState<string | null>(null);
  const [dims, setDims] = useState<{ w: number; h: number }>({ w: 1920, h: 1080 });
  const [rect, setRect] = useState<SelectionRect | null>(null);
  const draggingRef = useRef(false);

  useEffect(() => {
    let active = true;
    const safetyTimer = window.setTimeout(() => {
      if (active) {
        void invoke('cancel_ocr_overlay');
      }
    }, 5000);

    void invoke<[{ width: number; height: number }, string]>('get_ocr_capture_data')
      .then(([meta, dataUrl]) => {
        if (!active) return;
        window.clearTimeout(safetyTimer);
        setDims({ w: meta.width, h: meta.height });
        setBgSrc(dataUrl);
      })
      .catch(() => {
        window.clearTimeout(safetyTimer);
        void invoke('cancel_ocr_overlay');
      });

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        void invoke('cancel_ocr_overlay');
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => {
      active = false;
      window.clearTimeout(safetyTimer);
      window.removeEventListener('keydown', onKeyDown, true);
    };
  }, []);

  const normBox = rect
    ? {
        left: Math.min(rect.x1, rect.x2),
        top: Math.min(rect.y1, rect.y2),
        width: Math.abs(rect.x2 - rect.x1),
        height: Math.abs(rect.y2 - rect.y1),
      }
    : null;

  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    if (e.button === 2) {
      void invoke('cancel_ocr_overlay');
      return;
    }
    if (e.button !== 0) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    draggingRef.current = true;
    setRect({ x1: e.clientX, y1: e.clientY, x2: e.clientX, y2: e.clientY });
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!draggingRef.current) return;
    setRect((prev) => (prev ? { ...prev, x2: e.clientX, y2: e.clientY } : null));
  };

  const handlePointerUp = async (e: React.PointerEvent<HTMLDivElement>) => {
    if (!draggingRef.current) return;
    draggingRef.current = false;
    const cur = rect;
    if (!cur) return;

    const vw = window.innerWidth || 1;
    const vh = window.innerHeight || 1;
    const left = Math.min(cur.x1, e.clientX);
    const top = Math.min(cur.y1, e.clientY);
    const w = Math.abs(e.clientX - cur.x1);
    const h = Math.abs(e.clientY - cur.y1);

    if (w < 8 || h < 8) {
      void invoke('cancel_ocr_overlay');
      return;
    }

    try {
      await invoke('run_ocr_region', {
        normX: left / vw,
        normY: top / vh,
        normW: w / vw,
        normH: h / vh,
        lang: null,
      });
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      void emit('ocr-error', msg);
      void invoke('cancel_ocr_overlay');
    }
  };

  return (
    <div
      onPointerDown={handlePointerDown}
      onPointerMove={handlePointerMove}
      onPointerUp={handlePointerUp}
      onContextMenu={(e) => {
        e.preventDefault();
        void invoke('cancel_ocr_overlay');
      }}
      className="ui-chrome fixed inset-0 cursor-crosshair overflow-hidden bg-black/40"
    >
      {bgSrc && (
        <img
          src={bgSrc}
          alt=""
          draggable={false}
          className="pointer-events-none h-full w-full object-fill"
        />
      )}

      {/* Dim layer when no selection yet */}
      {!normBox && <div className="pointer-events-none fixed inset-0 bg-black/45" />}

      {/* Hint badge */}
      {!normBox && (
        <div className="pointer-events-none fixed top-5 left-1/2 -translate-x-1/2 rounded-full border border-white/15 bg-zinc-950/85 px-4 py-1.5 text-xs font-medium text-zinc-100 shadow-lg">
          Выделите область с текстом · Esc для отмены
        </div>
      )}

      {/* Clear selection cutout using huge box-shadow */}
      {normBox && normBox.width > 2 && normBox.height > 2 && (
        <div
          style={{
            left: `${normBox.left}px`,
            top: `${normBox.top}px`,
            width: `${normBox.width}px`,
            height: `${normBox.height}px`,
            boxShadow: '0 0 0 9999px rgba(0, 0, 0, 0.5)',
          }}
          className="pointer-events-none fixed border-2 border-cyan-400"
        >
          <span className="absolute -top-6 left-0 rounded bg-cyan-500 px-1.5 py-0.5 font-mono text-[10px] font-semibold text-slate-950">
            {Math.round((normBox.width / (window.innerWidth || 1)) * dims.w)}×
            {Math.round((normBox.height / (window.innerHeight || 1)) * dims.h)}
          </span>
        </div>
      )}
    </div>
  );
}
