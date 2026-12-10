'use client';

import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { useApp } from './store';

/** `true` cuando el estado guardado ya se cargó desde localStorage. */
export function useHydrated(): boolean {
  const [hydrated, setHydrated] = useState(false);
  useEffect(() => {
    setHydrated(useApp.persist.hasHydrated());
    return useApp.persist.onFinishHydration(() => setHydrated(true));
  }, []);
  return hydrated;
}

const reducedQuery = '(prefers-reduced-motion: reduce)';

/** Preferencia del sistema de reducir el movimiento. */
export function usePrefersReducedMotion(): boolean {
  return useSyncExternalStore(
    (notify) => {
      const mq = window.matchMedia(reducedQuery);
      mq.addEventListener('change', notify);
      return () => mq.removeEventListener('change', notify);
    },
    () => window.matchMedia(reducedQuery).matches,
    () => false,
  );
}

/** Cronómetro que avanza mientras `running` es verdadero. */
export function useStopwatch(running: boolean) {
  const [elapsed, setElapsed] = useState(0);
  const base = useRef(0);
  const startedAt = useRef<number | null>(null);

  useEffect(() => {
    if (!running) return;
    startedAt.current = performance.now();
    let frame = 0;
    const tick = () => {
      setElapsed(base.current + performance.now() - (startedAt.current ?? performance.now()));
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => {
      cancelAnimationFrame(frame);
      base.current += performance.now() - (startedAt.current ?? performance.now());
      startedAt.current = null;
    };
  }, [running]);

  const reset = useCallback(() => {
    base.current = 0;
    startedAt.current = running ? performance.now() : null;
    setElapsed(0);
  }, [running]);

  return { elapsed, reset };
}

/** Formato del cronómetro: m:ss.cc */
export function formatTime(ms: number): string {
  const total = Math.floor(ms / 10);
  const cs = total % 100;
  const s = Math.floor(total / 100) % 60;
  const m = Math.floor(total / 6000);
  return `${m}:${String(s).padStart(2, '0')}.${String(cs).padStart(2, '0')}`;
}
