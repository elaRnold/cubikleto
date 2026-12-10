// Compila el núcleo en Rust (core/) a WebAssembly y lo copia a web/public/wasm/.
//
// El crate no tiene dependencias ni scripts de build, así que basta con rustc
// y el target wasm32-unknown-unknown:
//   rustup target add wasm32-unknown-unknown
//
// Además escribe la huella de las fuentes (cubikleto_core.hash) que usa
// check-wasm.mjs. El .wasm y su huella se suben al repositorio.
import { spawnSync } from 'node:child_process';
import { copyFile, mkdir, stat, writeFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { homedir } from 'node:os';
import { core, coreHash, hashOut, wasmOut as out } from './core-hash.mjs';

const built = resolve(core, 'target/wasm32-unknown-unknown/release/cubikleto_core.wasm');

// rustup instala cargo en ~/.cargo/bin; lo añadimos por si la terminal aún no lo ve.
const env = { ...process.env };
const sep = process.platform === 'win32' ? ';' : ':';
env.PATH = `${resolve(homedir(), '.cargo', 'bin')}${sep}${env.PATH ?? ''}`;

const result = spawnSync('cargo', ['build', '--release', '--target', 'wasm32-unknown-unknown'], {
  cwd: core,
  env,
  stdio: 'inherit',
});

if (result.status !== 0) {
  // Si ya hay un .wasm compilado, el front puede seguir funcionando con él.
  const existing = await stat(out).catch(() => null);
  if (existing) {
    // check-wasm.mjs (en prebuild) avisará si ese .wasm ya no corresponde a core/.
    console.warn('\nNo se pudo compilar el núcleo en Rust; se usa el .wasm existente.');
    process.exit(0);
  }
  console.error('\nNo se pudo compilar el núcleo en Rust. Instala Rust (https://rustup.rs) y el target:');
  console.error('  rustup target add wasm32-unknown-unknown');
  process.exit(1);
}

await mkdir(dirname(out), { recursive: true });
await copyFile(built, out);
await writeFile(hashOut, `${await coreHash()}\n`);
console.log(`WASM listo: ${out}`);
