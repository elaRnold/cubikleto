'use client';

// Editor de los colores del cubo: un selector por cara. Lo usan Resolver
// (para pintar y ver el cubo) y Escanear (referencia de la detección y
// colores del esquema), así el usuario ajusta la app a su propio cubo.

import { useShallow } from 'zustand/react/shallow';
import { DEFAULT_FACE_COLORS } from '@/design/tokens';
import { FACE_LETTERS, FACE_NAMES } from '@/lib/cube';
import { useApp } from '@/lib/store';
import styles from './FaceColors.module.css';

// Orden visual: Arriba, Derecha / Frente, Abajo / Izquierda, Atrás.
const FACE_GRID = [0, 1, 2, 3, 4, 5];

interface Props {
  title?: string;
  hint?: string;
}

export function FaceColors({ title = 'Colores de las caras', hint }: Props) {
  const { palette, setFaceColor, resetPalette } = useApp(
    useShallow((s) => ({ palette: s.palette, setFaceColor: s.setFaceColor, resetPalette: s.resetPalette })),
  );
  const isDefault = palette.every((hex, i) => hex.toLowerCase() === DEFAULT_FACE_COLORS[i].toLowerCase());

  return (
    <section className="panel-section" aria-labelledby="face-colors-title">
      <div className={styles.header}>
        <h2 id="face-colors-title" className="t-title panel-title">
          {title}
        </h2>
        {!isDefault && (
          <button type="button" className="text-link t-small" onClick={resetPalette}>
            Restablecer
          </button>
        )}
      </div>
      {hint && <p className="t-small muted">{hint}</p>}
      <ul className={styles.faceGrid}>
        {FACE_GRID.map((face) => (
          <li key={face}>
            <label className={styles.faceCard}>
              <input
                type="color"
                className="visually-hidden"
                value={palette[face]}
                onChange={(e) => setFaceColor(face, e.target.value)}
                aria-label={`Color de la cara ${FACE_NAMES[face]} (${FACE_LETTERS[face]})`}
              />
              <span className={styles.swatch} style={{ background: palette[face] }} aria-hidden="true" />
              <span className={styles.faceName}>{FACE_NAMES[face]}</span>
              <span className={`t-move muted ${styles.faceLetter}`} aria-hidden="true">
                {FACE_LETTERS[face]}
              </span>
            </label>
          </li>
        ))}
      </ul>
    </section>
  );
}
