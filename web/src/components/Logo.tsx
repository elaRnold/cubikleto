import { COLOR } from '@/design/tokens';

// Cuadrícula 3×3 de la marca con los colores de las caras.
const CELLS = [
  'face-r', 'face-d', 'face-f',
  'face-b', 'face-u', 'face-d',
  'face-f', 'face-r', 'face-b',
] as const;

export function Logo({ className }: { className?: string }) {
  return (
    <svg className={className} viewBox="0 0 34 34" aria-hidden="true" focusable="false">
      <rect width="34" height="34" rx="6" fill={COLOR['cube-body']} />
      {CELLS.map((token, i) => (
        <rect
          key={i}
          x={3 + (i % 3) * 10}
          y={3 + Math.floor(i / 3) * 10}
          width="8"
          height="8"
          rx="1.5"
          fill={COLOR[token]}
        />
      ))}
    </svg>
  );
}
