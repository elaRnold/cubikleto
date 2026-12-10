'use client';

// Pantalla Resolver: escenario con el cubo 3D y el reproductor de la solución
// a la izquierda; colores, pincel y solución a la derecha.

import dynamic from 'next/dynamic';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { ChevronLeft, ChevronRight, Pause, Play, RotateCcw } from 'lucide-react';
import { useShallow } from 'zustand/react/shallow';
import { callCore } from '@/lib/core/client';
import { invertMove, isSolved, solvedState } from '@/lib/cube';
import { formatTime, useHydrated, usePrefersReducedMotion, useStopwatch } from '@/lib/hooks';
import { useApp } from '@/lib/store';
import type { Turn } from '@/components/cube/CubeView';
import { SolvePanel } from './SolvePanel';
import styles from './Solve.module.css';

const CubeView = dynamic(() => import('@/components/cube/CubeView'), {
  ssr: false,
  loading: () => <div className={styles.cubePlaceholder} aria-hidden="true" />,
});

/** Giro de capa: 260 ms reproduciendo; 220 ms paso a paso. */
const PLAY_MS = 260;
const STEP_MS = 220;

interface Solution {
  moves: string[];
  states: number[][];
}

interface PendingTurn extends Turn {
  to: number;
}

export function SolveScreen() {
  const { size, palette, brush, stored, setFacelets } = useApp(
    useShallow((s) => ({
      size: s.size,
      palette: s.palette,
      brush: s.brush,
      stored: s.facelets[s.size],
      setFacelets: s.setFacelets,
    })),
  );
  const hydrated = useHydrated();
  const reduceMotion = usePrefersReducedMotion();

  const [solution, setSolution] = useState<Solution | null>(null);
  const [step, setStep] = useState(0);
  const [turn, setTurn] = useState<PendingTurn | null>(null);
  const [playing, setPlaying] = useState(false);
  const [solving, setSolving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const turnId = useRef(0);
  const stopwatch = useStopwatch(playing || (turn !== null && solution !== null));

  // Primera visita (o tamaño nuevo): empezamos con un cubo mezclado.
  useEffect(() => {
    if (!hydrated || stored) return;
    let cancelled = false;
    callCore('scramble', { n: size }).then((r) => {
      if (!cancelled) setFacelets(size, r.facelets);
    });
    return () => {
      cancelled = true;
    };
  }, [hydrated, stored, size, setFacelets]);

  useEffect(() => {
    if (size === 4) callCore('warmUp', { n: 4 }).catch(() => {});
  }, [size]);

  const clearSolution = useCallback(() => {
    setSolution(null);
    setStep(0);
    setTurn(null);
    setPlaying(false);
    setError(null);
    stopwatch.reset();
  }, [stopwatch]);

  // Cambiar de tamaño o recibir un cubo escaneado invalida la solución.
  useEffect(() => {
    clearSolution();
  }, [size, stored]); // clearSolution cambia en cada render; solo importan estos dos.

  const facelets = useMemo(
    () => solution?.states[step] ?? stored ?? solvedState(size),
    [solution, step, stored, size],
  );
  const total = solution?.moves.length ?? 0;

  const startTurn = useCallback(
    (from: number, forward: boolean, duration: number) => {
      if (!solution) return;
      const move = forward ? solution.moves[from] : invertMove(solution.moves[from - 1]);
      turnId.current += 1;
      setTurn({ id: turnId.current, move, duration: reduceMotion ? 0 : duration, to: forward ? from + 1 : from - 1 });
    },
    [solution, reduceMotion],
  );

  const onTurnEnd = useCallback(
    (id: number) => {
      if (!turn || turn.id !== id) return;
      setStep(turn.to);
      if (playing && solution && turn.to < solution.moves.length) {
        turnId.current += 1;
        setTurn({
          id: turnId.current,
          move: solution.moves[turn.to],
          duration: reduceMotion ? 0 : PLAY_MS,
          to: turn.to + 1,
        });
      } else {
        setTurn(null);
        if (solution && turn.to >= solution.moves.length) setPlaying(false);
      }
    },
    [turn, playing, solution, reduceMotion],
  );

  const solve = async () => {
    setSolving(true);
    setError(null);
    setPlaying(false);
    setTurn(null);
    try {
      const result = await callCore('solve', { n: size, facelets: [...facelets] });
      setSolution(result);
      setStep(0);
      stopwatch.reset();
    } catch (e) {
      setSolution(null);
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setSolving(false);
    }
  };

  const togglePlay = () => {
    if (!solution || total === 0) return;
    if (playing) {
      setPlaying(false);
      return;
    }
    let from = step;
    if (step >= total) {
      from = 0;
      setStep(0);
      stopwatch.reset();
    }
    setPlaying(true);
    if (!turn) startTurn(from, true, PLAY_MS);
  };

  const next = () => {
    if (!solution || turn || step >= total) return;
    setPlaying(false);
    startTurn(step, true, STEP_MS);
  };

  const prev = () => {
    if (!solution || turn || step <= 0) return;
    setPlaying(false);
    startTurn(step, false, STEP_MS);
  };

  const rewind = () => {
    setPlaying(false);
    setTurn(null);
    setStep(0);
    stopwatch.reset();
  };

  // Flechas ← → del teclado: paso anterior / siguiente de la solución.
  // Se usa una ref para que el listener vea siempre los manejadores actuales.
  const stepKeys = useRef({ next, prev });
  stepKeys.current = { next, prev };
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.altKey || e.ctrlKey || e.metaKey || e.shiftKey || e.defaultPrevented) return;
      if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return;
      // No robamos las flechas a campos de texto, deslizadores ni selectores.
      const t = e.target as HTMLElement | null;
      if (t && (t.isContentEditable || t.closest('input, textarea, select, [role="slider"]'))) return;
      e.preventDefault();
      if (e.key === 'ArrowRight') stepKeys.current.next();
      else stepKeys.current.prev();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  const jumpTo = (k: number) => {
    setPlaying(false);
    setTurn(null);
    setStep(k);
  };

  const paint = (index: number) => {
    const painted = [...facelets];
    painted[index] = brush;
    setFacelets(size, painted);
  };

  const scramble = () => {
    callCore('scramble', { n: size }).then((r) => setFacelets(size, r.facelets));
  };

  const resetSolved = () => setFacelets(size, solvedState(size));

  const status = (() => {
    if (!hydrated || !stored) return 'Cargando…';
    if (solving) return 'Resolviendo…';
    if (error) return 'Revisa los colores';
    if (solution && total > 0) {
      if (turn) return `Paso ${Math.max(turn.to, step)} de ${total}`;
      if (step >= total) return '¡Resuelto!';
      if (step > 0) return playing ? `Paso ${step} de ${total}` : 'En pausa';
    }
    return `Cubo ${size}×${size} · ${isSolved(size, facelets) ? 'resuelto' : 'mezclado'}`;
  })();

  const label = `Cubo ${size}×${size}, ${isSolved(size, facelets) ? 'resuelto' : 'mezclado'}. Arrastra para girar la vista.`;

  return (
    <main className="workspace">
      <section className={styles.stage} aria-label="Cubo">
        <div className={styles.halo} aria-hidden="true" />
        <div className={styles.floor} aria-hidden="true" />

        <header className={styles.stageHeader}>
          <div className={styles.stageIntro}>
            <p className={`t-status status-line ${status === '¡Resuelto!' ? styles.celebrate : ''}`} role="status">
              {status}
            </p>
            <p className="muted">Arrastra para girar · toca una pegatina para pintarla</p>
            <p className={styles.quickActions}>
              <button type="button" className="text-link" onClick={scramble} disabled={!hydrated}>
                Mezclar
              </button>
              <button type="button" className="text-link" onClick={resetSolved} disabled={!hydrated}>
                Dejar resuelto
              </button>
            </p>
          </div>
          <div className={styles.timer}>
            <span className="t-small muted">Tiempo</span>
            <span className={`t-timer ${styles.timerValue}`} aria-live="off">
              {formatTime(stopwatch.elapsed)}
            </span>
          </div>
        </header>

        <div className={styles.cube} role="img" aria-label={label}>
          {hydrated && stored ? (
            <CubeView
              key={size}
              n={size}
              facelets={facelets}
              palette={palette}
              turn={turn}
              onTurnEnd={onTurnEnd}
              onStickerTap={paint}
            />
          ) : (
            <div className={styles.cubePlaceholder} />
          )}
        </div>

        <div className={styles.playback} role="group" aria-label="Reproducción de la solución">
          <button type="button" className="btn icon-btn" onClick={rewind} disabled={!solution || step === 0} aria-label="Volver al inicio">
            <RotateCcw size={20} strokeWidth={2} aria-hidden="true" />
          </button>
          <button type="button" className="btn icon-btn" onClick={prev} disabled={!solution || step === 0 || !!turn} aria-label="Movimiento anterior" aria-keyshortcuts="ArrowLeft" title="Movimiento anterior (←)">
            <ChevronLeft size={22} strokeWidth={2} aria-hidden="true" />
          </button>
          <button
            type="button"
            className="btn icon-btn is-play"
            onClick={togglePlay}
            disabled={!solution || total === 0}
            aria-label={playing ? 'Pausar' : 'Reproducir solución'}
          >
            {playing ? (
              <Pause size={20} fill="currentColor" strokeWidth={0} aria-hidden="true" />
            ) : (
              <Play size={20} fill="currentColor" strokeWidth={0} aria-hidden="true" />
            )}
          </button>
          <button type="button" className="btn icon-btn" onClick={next} disabled={!solution || step >= total || !!turn} aria-label="Movimiento siguiente" aria-keyshortcuts="ArrowRight" title="Movimiento siguiente (→)">
            <ChevronRight size={22} strokeWidth={2} aria-hidden="true" />
          </button>
          <progress className={`progress ${styles.progress}`} max={Math.max(total, 1)} value={step} aria-label="Progreso de la solución" />
          <span className={`t-move muted ${styles.counter}`}>
            {step} / {total}
          </span>
        </div>
      </section>

      <SolvePanel
        solution={solution}
        step={step}
        animatingTo={turn?.to ?? null}
        solving={solving}
        error={error}
        onSolve={solve}
        onJump={jumpTo}
      />
    </main>
  );
}
