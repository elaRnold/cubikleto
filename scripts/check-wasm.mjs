// Comprueba que web/public/wasm/cubikleto_core.wasm está compilado a partir
// del código actual de core/. El .wasm se sube al repositorio (el build de
// Amplify no tiene Rust), así que hay que recompilarlo antes de subir cambios
// del núcleo:  cd web && npm run wasm
import { readFile, stat } from 'node:fs/promises';
import { coreHash, hashOut, wasmOut } from './core-hash.mjs';

const fail = (msg) => {
  console.error(`\n✖ ${msg}\n  Compílalo y súbelo junto con el cambio:  cd web && npm run wasm\n`);
  process.exit(1);
};

if (!(await stat(wasmOut).catch(() => null))) fail('Falta web/public/wasm/cubikleto_core.wasm.');
const stored = (await readFile(hashOut, 'utf8').catch(() => '')).trim();
if (!stored) fail('Falta la huella web/public/wasm/cubikleto_core.hash.');
if (stored !== (await coreHash())) fail('El .wasm está desactualizado: core/ cambió desde la última compilación.');
console.log('✔ El .wasm corresponde al código actual de core/.');
