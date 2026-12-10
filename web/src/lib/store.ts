// Estado compartido entre las vistas Resolver y Escanear.
// Se guarda en localStorage: tamaño, colores de las caras, pincel y estado de cada cubo.
import { create } from 'zustand';
import { createJSONStorage, persist } from 'zustand/middleware';
import { DEFAULT_FACE_COLORS } from '@/design/tokens';
import type { Size } from './cube';

interface AppState {
  size: Size;
  /** Color de cada cara (hex), en el orden U R F D L B. */
  palette: string[];
  brush: number;
  /** Estado de cada tamaño; `null` hasta la primera mezcla. */
  facelets: Record<Size, number[] | null>;
  setSize: (size: Size) => void;
  setFaceColor: (face: number, hex: string) => void;
  resetPalette: () => void;
  setBrush: (color: number) => void;
  setFacelets: (size: Size, facelets: number[]) => void;
}

export const useApp = create<AppState>()(
  persist(
    (set) => ({
      size: 3,
      palette: [...DEFAULT_FACE_COLORS],
      brush: 0,
      facelets: { 3: null, 4: null },
      setSize: (size) => set({ size }),
      setFaceColor: (face, hex) =>
        set((s) => {
          const palette = [...s.palette];
          palette[face] = hex;
          return { palette };
        }),
      resetPalette: () => set({ palette: [...DEFAULT_FACE_COLORS] }),
      setBrush: (brush) => set({ brush }),
      setFacelets: (size, facelets) => set((s) => ({ facelets: { ...s.facelets, [size]: facelets } })),
    }),
    {
      name: 'cubikleto',
      version: 1,
      storage: createJSONStorage(() => localStorage),
      // Se rehidrata tras montar (ver StoreHydrator) para no romper el HTML del servidor.
      skipHydration: true,
    },
  ),
);
