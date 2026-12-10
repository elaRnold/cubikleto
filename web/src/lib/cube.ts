// Geometría y notación del cubo en el front.
//
// Usa exactamente la misma convención de pegatinas que el núcleo en Rust
// (core/src/cube.rs): caras U R F D L B, N×N pegatinas por cara en orden
// fila a fila, y coordenadas «dobladas» (centros de cubito en 2i-(N-1),
// planos de cara en ±N).

export type Size = 3 | 4;
export type Vec3 = [number, number, number];

export const FACE_LETTERS = ['U', 'R', 'F', 'D', 'L', 'B'] as const;
export const FACE_NAMES = ['Arriba', 'Derecha', 'Frente', 'Abajo', 'Izquierda', 'Atrás'] as const;

export const NORMALS: Vec3[] = [
  [0, 1, 0],
  [1, 0, 0],
  [0, 0, 1],
  [0, -1, 0],
  [-1, 0, 0],
  [0, 0, -1],
];

/** Posición (doblada) y normal de la pegatina `idx` en un cubo N×N. */
export function stickerGeometry(n: number, idx: number): { pos: Vec3; normal: Vec3; face: number } {
  const nn = n * n;
  const face = Math.floor(idx / nn);
  const r = Math.floor((idx % nn) / n);
  const c = idx % n;
  const cc = 2 * c - (n - 1);
  const rr = 2 * r - (n - 1);
  const pos: Vec3 = (() => {
    switch (face) {
      case 0:
        return [cc, n, rr];
      case 1:
        return [n, -rr, -cc];
      case 2:
        return [cc, -rr, n];
      case 3:
        return [cc, -n, -rr];
      case 4:
        return [-n, -rr, cc];
      default:
        return [-cc, -rr, -n];
    }
  })();
  return { pos, normal: NORMALS[face], face };
}

export function solvedState(n: Size): number[] {
  return Array.from({ length: 6 * n * n }, (_, i) => Math.floor(i / (n * n)));
}

export function isSolved(n: Size, state: readonly number[]): boolean {
  const nn = n * n;
  for (let f = 0; f < 6; f++) {
    const first = state[f * nn];
    for (let i = 1; i < nn; i++) if (state[f * nn + i] !== first) return false;
  }
  return true;
}

export interface ParsedMove {
  face: number;
  wide: boolean;
  /** Cuartos de vuelta en sentido horario: 1, 2 o 3 (= antihorario). */
  turns: 1 | 2 | 3;
}

export function parseMove(move: string): ParsedMove {
  const face = FACE_LETTERS.indexOf(move[0] as (typeof FACE_LETTERS)[number]);
  if (face < 0) throw new Error(`Movimiento desconocido: ${move}`);
  const wide = move[1] === 'w';
  const suffix = move.slice(wide ? 2 : 1);
  const turns = suffix === '2' ? 2 : suffix === "'" ? 3 : 1;
  return { face, wide, turns };
}

export function invertMove(move: string): string {
  const { face, wide, turns } = parseMove(move);
  const inv = 4 - turns;
  return `${FACE_LETTERS[face]}${wide ? 'w' : ''}${inv === 2 ? '2' : inv === 3 ? "'" : ''}`;
}

/** Orden de escaneo y cómo orientar el cubo en cada foto. */
export const SCAN_ORDER = [
  { face: 0, hold: 'el Frente (F) mirándote' },
  { face: 2, hold: 'la cara de Arriba (U) hacia arriba' },
  { face: 1, hold: 'la cara de Arriba (U) hacia arriba' },
  { face: 5, hold: 'la cara de Arriba (U) hacia arriba' },
  { face: 4, hold: 'la cara de Arriba (U) hacia arriba' },
  { face: 3, hold: 'el Frente (F) hacia arriba' },
] as const;

export function hexToRgb(hex: string): [number, number, number] {
  const v = parseInt(hex.replace('#', ''), 16);
  return [(v >> 16) & 255, (v >> 8) & 255, v & 255];
}
