// Genera los tokens del front a partir de design/sistema/tokens.json, que es
// la única fuente de verdad del sistema de diseño.
//
// Salidas:
//   web/src/styles/tokens.css       variables CSS y clases de estilos de texto
//   web/src/design/tokens.ts        paleta por defecto de las caras para TypeScript
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const tokens = JSON.parse(await readFile(resolve(root, 'design/sistema/tokens.json'), 'utf8'));

const banner = '/* Archivo generado por scripts/sync-tokens.mjs desde design/sistema/tokens.json. No editar a mano. */';

// Las familias se encadenan con las variables que inyecta next/font.
const fontVars = { display: '--font-chakra-petch', mono: '--font-share-tech-mono' };

const css = [banner, ':root {'];
for (const t of tokens.color.tokens) css.push(`  --${t.name}: ${t.value};`);
for (const t of tokens.spacing.tokens) css.push(`  --${t.name}: ${t.value};`);
for (const t of tokens.radius.tokens) css.push(`  --${t.name}: ${t.value};`);
for (const t of tokens.shadow.tokens) css.push(`  --${t.name}: ${t.value};`);
for (const [name, stack] of Object.entries(tokens.type.families)) {
  css.push(`  --font-${name}: var(${fontVars[name]}), ${stack};`);
}
css.push('}', '');

for (const group of tokens.type.groups) {
  for (const s of group.styles) {
    css.push(`.t-${s.name} {`);
    css.push(`  font-family: var(--font-${group.family});`);
    css.push(`  font-size: ${s.fontSize};`);
    css.push(`  line-height: ${s.lineHeight};`);
    css.push(`  font-weight: ${s.fontWeight};`);
    css.push(`  letter-spacing: ${s.letterSpacing ?? '0'};`);
    css.push('}');
  }
}
css.push('');

const byName = Object.fromEntries(tokens.color.tokens.map((t) => [t.name, t.value]));
// Orden de caras del núcleo en Rust: U R F D L B.
const faceOrder = ['u', 'r', 'f', 'd', 'l', 'b'];
const ts = [
  '// Archivo generado por scripts/sync-tokens.mjs desde design/sistema/tokens.json. No editar a mano.',
  '',
  '/** Colores por defecto de las caras, en el orden U R F D L B. */',
  `export const DEFAULT_FACE_COLORS = ${JSON.stringify(faceOrder.map((f) => byName[`face-${f}`]))} as const;`,
  '',
  '/** Valores de color del sistema, por nombre de token. */',
  `export const COLOR = ${JSON.stringify(byName, null, 2)} as const;`,
  '',
];

await mkdir(resolve(root, 'web/src/styles'), { recursive: true });
await mkdir(resolve(root, 'web/src/design'), { recursive: true });
await writeFile(resolve(root, 'web/src/styles/tokens.css'), css.join('\n'));
await writeFile(resolve(root, 'web/src/design/tokens.ts'), ts.join('\n'));
console.log('Tokens sincronizados.');
