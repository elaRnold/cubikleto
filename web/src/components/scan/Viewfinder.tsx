'use client';

// Visor de escaneo: muestra la cámara, una foto subida o el cubo de ejemplo,
// con la guía cuadrada encima, y recorta la zona de la guía al tomar la foto.

import { forwardRef, useEffect, useImperativeHandle, useRef, useState } from 'react';
import { drawSamplePhoto, type Rect } from './samplePhoto';
import styles from './Scan.module.css';

export type Source = 'sample' | 'camera' | 'upload';

export interface Capture {
  rgba: Uint8ClampedArray;
  width: number;
  height: number;
}

export interface ViewfinderHandle {
  capture: () => Capture | null;
}

interface Props {
  n: number;
  source: Source;
  stream: MediaStream | null;
  image: HTMLImageElement | null;
  /** Colores de la cara actual del cubo de ejemplo (n×n hex). */
  sampleColors: string[] | null;
  sampleSeed: number;
  badge: string;
  message: string | null;
}

const CAPTURE_SIZE = 360;

export const Viewfinder = forwardRef<ViewfinderHandle, Props>(function Viewfinder(
  { n, source, stream, image, sampleColors, sampleSeed, badge, message },
  ref,
) {
  const box = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const video = useRef<HTMLVideoElement>(null);
  const [size, setSize] = useState({ w: 0, h: 0 });
  // Encuadre de la foto subida: desplazamiento y zoom.
  const [view, setView] = useState({ x: 0, y: 0, zoom: 1 });
  const drag = useRef<{ x: number; y: number; vx: number; vy: number } | null>(null);

  const guideSize = Math.round(Math.min(size.w, size.h) * 0.7);
  const guide: Rect = { x: (size.w - guideSize) / 2, y: (size.h - guideSize) / 2, size: guideSize };

  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const ro = new ResizeObserver(([entry]) => {
      const { width, height } = entry.contentRect;
      setSize({ w: Math.round(width), h: Math.round(height) });
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  useEffect(() => {
    if (video.current) video.current.srcObject = stream;
  }, [stream, source]);

  useEffect(() => setView({ x: 0, y: 0, zoom: 1 }), [image]);

  // Dibuja el cubo de ejemplo o la foto subida en el lienzo.
  useEffect(() => {
    const c = canvas.current;
    if (!c || size.w === 0 || size.h === 0 || source === 'camera') return;
    const dpr = window.devicePixelRatio || 1;
    c.width = Math.round(size.w * dpr);
    c.height = Math.round(size.h * dpr);
    const ctx = c.getContext('2d', { willReadFrequently: true });
    if (!ctx) return;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    if (source === 'sample' && sampleColors) {
      drawSamplePhoto(ctx, size.w, size.h, guide, sampleColors, n, sampleSeed);
    } else if (source === 'upload' && image) {
      ctx.fillStyle = '#0b0b1a';
      ctx.fillRect(0, 0, size.w, size.h);
      const scale = Math.min(size.w / image.naturalWidth, size.h / image.naturalHeight) * view.zoom;
      const w = image.naturalWidth * scale;
      const h = image.naturalHeight * scale;
      ctx.drawImage(image, (size.w - w) / 2 + view.x, (size.h - h) / 2 + view.y, w, h);
    }
    // guide depende de size; sampleColors/seed cambian por cara.
  }, [size.w, size.h, source, sampleColors, sampleSeed, image, view, n]);

  useImperativeHandle(ref, () => ({
    capture() {
      if (guide.size <= 0) return null;
      const out = document.createElement('canvas');
      out.width = CAPTURE_SIZE;
      out.height = CAPTURE_SIZE;
      const ctx = out.getContext('2d', { willReadFrequently: true });
      if (!ctx) return null;
      if (source === 'camera') {
        const v = video.current;
        if (!v || v.videoWidth === 0) return null;
        // El vídeo se muestra con object-fit: cover; se deshace esa transformación.
        const scale = Math.max(size.w / v.videoWidth, size.h / v.videoHeight);
        const ox = (size.w - v.videoWidth * scale) / 2;
        const oy = (size.h - v.videoHeight * scale) / 2;
        const sx = (guide.x - ox) / scale;
        const sy = (guide.y - oy) / scale;
        const ss = guide.size / scale;
        ctx.drawImage(v, sx, sy, ss, ss, 0, 0, CAPTURE_SIZE, CAPTURE_SIZE);
      } else {
        const c = canvas.current;
        if (!c) return null;
        const dpr = c.width / size.w;
        ctx.drawImage(
          c,
          guide.x * dpr,
          guide.y * dpr,
          guide.size * dpr,
          guide.size * dpr,
          0,
          0,
          CAPTURE_SIZE,
          CAPTURE_SIZE,
        );
      }
      const data = ctx.getImageData(0, 0, CAPTURE_SIZE, CAPTURE_SIZE);
      return { rgba: data.data, width: CAPTURE_SIZE, height: CAPTURE_SIZE };
    },
  }));

  const pannable = source === 'upload' && image !== null;

  return (
    <div
      ref={box}
      className={styles.viewfinder}
      data-pannable={pannable || undefined}
      onPointerDown={(e) => {
        if (!pannable) return;
        e.currentTarget.setPointerCapture(e.pointerId);
        drag.current = { x: e.clientX, y: e.clientY, vx: view.x, vy: view.y };
      }}
      onPointerMove={(e) => {
        const d = drag.current;
        if (!d) return;
        setView((v) => ({ ...v, x: d.vx + e.clientX - d.x, y: d.vy + e.clientY - d.y }));
      }}
      onPointerUp={() => {
        drag.current = null;
      }}
      onWheel={(e) => {
        if (!pannable) return;
        setView((v) => ({ ...v, zoom: Math.min(6, Math.max(0.5, v.zoom * (e.deltaY < 0 ? 1.1 : 0.9))) }));
      }}
    >
      {source === 'camera' ? (
        <video ref={video} className={styles.media} autoPlay playsInline muted aria-label="Vista de la cámara" />
      ) : (
        <canvas ref={canvas} className={styles.media} aria-hidden="true" />
      )}

      {guide.size > 0 && (
        <div
          className={styles.guide}
          style={{ left: guide.x, top: guide.y, width: guide.size, height: guide.size, '--n': n } as React.CSSProperties}
          aria-hidden="true"
        >
          <span className={styles.cornerTL} />
          <span className={styles.cornerBR} />
        </div>
      )}

      {message && (
        <p className={styles.viewMessage} role="alert">
          {message}
        </p>
      )}

      <span className={`t-status ${styles.badge}`}>{badge}</span>

      {pannable && (
        <label className={styles.zoom}>
          <span className="t-small">Zoom</span>
          <input
            type="range"
            min={0.5}
            max={6}
            step={0.05}
            value={view.zoom}
            onChange={(e) => setView((v) => ({ ...v, zoom: Number(e.target.value) }))}
            onPointerDown={(e) => e.stopPropagation()}
          />
        </label>
      )}
    </div>
  );
});
