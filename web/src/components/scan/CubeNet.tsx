'use client';

// Esquema del cubo desplegado en cruz. Cada casilla es un botón: tocarla
// la selecciona para elegir su color. Las dudosas parpadean con borde magenta.

import { FACE_LETTERS, FACE_NAMES } from '@/lib/cube';
import styles from './Scan.module.css';

// Posición de cada cara en la cruz (columna, fila).
const PLACE: Record<number, [number, number]> = {
  0: [2, 1],
  4: [1, 2],
  2: [2, 2],
  1: [3, 2],
  5: [4, 2],
  3: [2, 3],
};

interface Props {
  n: number;
  labels: number[];
  doubtful: boolean[];
  palette: string[];
  currentFace: number | null;
  /** Casilla seleccionada para corregir. */
  selected: number | null;
  onTap: (index: number) => void;
}

export function CubeNet({ n, labels, doubtful, palette, currentFace, selected, onTap }: Props) {
  const nn = n * n;
  return (
    <div className={styles.net} style={{ '--n': n } as React.CSSProperties}>
      {[0, 4, 2, 1, 5, 3].map((face) => {
        const [col, row] = PLACE[face];
        const scanned = labels[face * nn] >= 0;
        return (
          <div
            key={face}
            role="group"
            aria-label={`${FACE_NAMES[face]} (${FACE_LETTERS[face]})${scanned ? '' : ', aún sin escanear'}`}
            className={styles.netFace}
            data-current={face === currentFace || undefined}
            data-empty={!scanned || undefined}
            style={{ gridColumn: col, gridRow: row }}
          >
            {Array.from({ length: nn }, (_, k) => {
              const index = face * nn + k;
              const label = labels[index];
              if (label < 0) return <span key={k} className={styles.netCell} />;
              return (
                <button
                  key={k}
                  type="button"
                  className={styles.netCell}
                  style={{ background: palette[label] }}
                  data-doubtful={doubtful[index] || undefined}
                  aria-pressed={selected === index}
                  aria-label={`${FACE_NAMES[face]}, fila ${Math.floor(k / n) + 1}, columna ${(k % n) + 1}: color de ${FACE_NAMES[label]}${doubtful[index] ? ', dudosa' : ''}. Toca para elegir su color.`}
                  onClick={() => onTap(index)}
                />
              );
            })}
          </div>
        );
      })}
    </div>
  );
}
