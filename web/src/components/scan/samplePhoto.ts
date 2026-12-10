// «Foto» sintética de una cara para el cubo de ejemplo: permite probar todo
// el flujo de escaneo (muestreo + detección en Rust) sin cámara ni imágenes.

export interface Rect {
  x: number;
  y: number;
  size: number;
}

function shade(hex: string, factor: number): string {
  const v = parseInt(hex.slice(1), 16);
  const ch = (s: number) => Math.max(0, Math.min(255, Math.round(((v >> s) & 255) * factor)));
  return `rgb(${ch(16)}, ${ch(8)}, ${ch(0)})`;
}

/** Dibuja la cara con colores `colors` (n×n, hex) centrada en la guía. */
export function drawSamplePhoto(
  ctx: CanvasRenderingContext2D,
  width: number,
  height: number,
  guide: Rect,
  colors: string[],
  n: number,
  seed: number,
) {
  let s = seed || 1;
  const rand = () => {
    s = (s * 1664525 + 1013904223) >>> 0;
    return s / 2 ** 32;
  };

  // Fondo: mesa oscura con luz suave.
  const bg = ctx.createRadialGradient(width * 0.4, height * 0.3, 0, width * 0.5, height * 0.5, Math.max(width, height));
  bg.addColorStop(0, '#2a2838');
  bg.addColorStop(1, '#121220');
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, width, height);

  const cx = guide.x + guide.size / 2;
  const cy = guide.y + guide.size / 2;
  const size = guide.size * 1.02;
  const angle = ((-2.5 + (rand() - 0.5) * 2) * Math.PI) / 180;

  ctx.save();
  ctx.translate(cx + (rand() - 0.5) * 6, cy + (rand() - 0.5) * 6);
  ctx.rotate(angle);

  // Cuerpo del cubo con sombra.
  ctx.shadowColor = 'rgba(0, 0, 0, 0.6)';
  ctx.shadowBlur = size * 0.08;
  ctx.shadowOffsetY = size * 0.03;
  ctx.fillStyle = '#0c0c12';
  ctx.beginPath();
  ctx.roundRect(-size / 2, -size / 2, size, size, size * 0.05);
  ctx.fill();
  ctx.shadowColor = 'transparent';

  const cell = size / n;
  const inset = cell * 0.07;
  for (let r = 0; r < n; r++) {
    for (let c = 0; c < n; c++) {
      const x = -size / 2 + c * cell + inset;
      const y = -size / 2 + r * cell + inset;
      const w = cell - 2 * inset;
      // Luz que cae desde arriba a la izquierda, con algo de variación por pegatina.
      const light = 0.86 + (1 - (r + c) / (2 * n)) * 0.12 + (rand() - 0.5) * 0.06;
      ctx.fillStyle = shade(colors[r * n + c], light);
      ctx.beginPath();
      ctx.roundRect(x, y, w, w, w * 0.12);
      ctx.fill();
      const gloss = ctx.createLinearGradient(x, y, x + w, y + w);
      gloss.addColorStop(0, 'rgba(255,255,255,0.16)');
      gloss.addColorStop(0.5, 'rgba(255,255,255,0)');
      ctx.fillStyle = gloss;
      ctx.fill();
    }
  }
  ctx.restore();

  // Grano del sensor.
  const grain = ctx.getImageData(0, 0, width, height);
  const d = grain.data;
  for (let i = 0; i < d.length; i += 4) {
    const g = (rand() - 0.5) * 14;
    d[i] += g;
    d[i + 1] += g;
    d[i + 2] += g;
  }
  ctx.putImageData(grain, 0, 0);
}
