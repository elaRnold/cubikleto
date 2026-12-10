// Huella de las fuentes del núcleo en Rust (core/): Cargo.toml, Cargo.lock y
// todo core/src. Se guarda junto al .wasm compilado para poder comprobar que
// el binario subido al repositorio corresponde al código actual.
//
// Los saltos de línea se normalizan (CRLF → LF) para que la huella sea la
// misma en Windows y en Linux (p. ej. en el build de Amplify).
import { createHash } from 'node:crypto';
import { readdir, readFile } from 'node:fs/promises';
import { dirname, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
export const core = resolve(root, 'core');
export const wasmOut = resolve(root, 'web/public/wasm/cubikleto_core.wasm');
export const hashOut = resolve(root, 'web/public/wasm/cubikleto_core.hash');

async function listFiles(dir) {
  const entries = await readdir(dir, { withFileTypes: true });
  const nested = await Promise.all(
    entries.map((e) => (e.isDirectory() ? listFiles(resolve(dir, e.name)) : [resolve(dir, e.name)])),
  );
  return nested.flat();
}

export async function coreHash() {
  const files = [resolve(core, 'Cargo.toml'), resolve(core, 'Cargo.lock'), ...(await listFiles(resolve(core, 'src')))];
  const paths = files.map((f) => relative(core, f).replaceAll('\\', '/')).sort();
  const hash = createHash('sha256');
  for (const p of paths) {
    const text = (await readFile(resolve(core, p), 'utf8')).replaceAll('\r\n', '\n');
    hash.update(`${p}\0${text}\0`);
  }
  return hash.digest('hex');
}
