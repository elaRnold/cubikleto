'use client';

import Link from 'next/link';
import { useEffect, useRef } from 'react';
import { Camera } from 'lucide-react';
import { useShallow } from 'zustand/react/shallow';
import { FACE_NAMES } from '@/lib/cube';
import { useApp } from '@/lib/store';
import { FaceColors } from '../FaceColors';
import styles from './Solve.module.css';

interface Props {
  solution: { moves: string[] } | null;
  step: number;
  /** Paso al que lleva el giro que se está animando, si hay uno. */
  animatingTo: number | null;
  solving: boolean;
  error: string | null;
  onSolve: () => void;
  onJump: (step: number) => void;
}

export function SolvePanel({ solution, step, animatingTo, solving, error, onSolve, onJump }: Props) {
  const { palette, brush, setBrush } = useApp(
    useShallow((s) => ({ palette: s.palette, brush: s.brush, setBrush: s.setBrush })),
  );
  const listRef = useRef<HTMLOListElement>(null);

  // El movimiento en curso (o el siguiente) siempre queda a la vista en la lista.
  const current = animatingTo !== null ? Math.min(step, animatingTo) : step;
  useEffect(() => {
    const list = listRef.current;
    const chip = list?.children[current] as HTMLElement | undefined;
    if (!list || !chip) return;
    const top = chip.offsetTop - list.offsetTop;
    if (top < list.scrollTop || top + chip.offsetHeight > list.scrollTop + list.clientHeight) {
      list.scrollTo({ top: top - list.clientHeight / 2, behavior: 'smooth' });
    }
  }, [current]);

  const moves = solution?.moves ?? [];

  return (
    <aside className="side-panel" aria-label="Configuración del cubo y solución">
      <div className="panel-section">
        <Link href="/scan" className={`btn btn-cyan t-button ${styles.scanButton}`}>
          <Camera size={22} strokeWidth={2} aria-hidden="true" />
          Escanear mi cubo
        </Link>
        <p className="t-small muted">Fotografía las 6 caras y la página leerá los colores.</p>
      </div>

      <FaceColors />

      <section className="panel-section" aria-labelledby="brush-title">
        <h2 id="brush-title" className="t-title panel-title">
          Pincel
        </h2>
        <div className={styles.brush} role="group" aria-label="Color del pincel">
          {palette.map((hex, i) => (
            <button
              key={i}
              type="button"
              className={styles.brushSwatch}
              style={{ background: hex }}
              aria-pressed={brush === i}
              aria-label={`Color de ${FACE_NAMES[i]}`}
              onClick={() => setBrush(i)}
            />
          ))}
        </div>
        <p className="t-small muted">Elige un color y toca una pegatina</p>
      </section>

      <button type="button" className={`btn btn-primary t-button ${styles.solveButton}`} onClick={onSolve} disabled={solving}>
        {solving ? 'Resolviendo…' : 'Resolver'}
      </button>

      <section className="panel-section" aria-labelledby="solution-title">
        <div className={styles.solutionHeader}>
          <h2 id="solution-title" className="t-title panel-title">
            Solución
          </h2>
          <span className="t-small muted">{solution ? `${moves.length} movimientos` : '—'}</span>
        </div>

        {error ? (
          <p className={styles.error} role="alert">
            {error}
          </p>
        ) : solving ? (
          <p className="muted">Calculando la solución…</p>
        ) : !solution ? (
          <p className="muted">Pulsa Resolver para obtener la solución.</p>
        ) : moves.length === 0 ? (
          <p className="muted">Ya está resuelto. Mézclalo o pinta algunas pegatinas.</p>
        ) : (
          <ol ref={listRef} className={styles.moves} aria-label="Movimientos">
            {moves.map((m, i) => {
              const state =
                animatingTo !== null && i === Math.min(step, animatingTo)
                  ? 'turning'
                  : i === step
                    ? 'next'
                    : i < step
                      ? 'done'
                      : 'todo';
              return (
                <li key={i}>
                  <button
                    type="button"
                    className={`t-move ${styles.chip}`}
                    data-state={state}
                    aria-current={state === 'turning' || state === 'next' ? 'step' : undefined}
                    aria-label={`Movimiento ${i + 1}: ${m}`}
                    onClick={() => onJump(i)}
                  >
                    {m}
                  </button>
                </li>
              );
            })}
          </ol>
        )}
        {moves.length > 0 && (
          <p className={`t-small muted ${styles.keysHint}`}>
            Usa <kbd>←</kbd> <kbd>→</kbd> para retroceder o avanzar un paso.
          </p>
        )}
      </section>
    </aside>
  );
}
