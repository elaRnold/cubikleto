// Puente con el núcleo en Rust compilado a WebAssembly (core/src/ffi.rs).
//
// El módulo no tiene importaciones: solo exporta memoria y funciones con una
// ABI en C. Cada llamada copia la entrada a memoria reservada con `ck_alloc`,
// ejecuta la función y lee el resultado (o el mensaje de error) del búfer
// interno con `ck_result_ptr` / `ck_result_len`.

interface CoreExports {
  memory: WebAssembly.Memory;
  ck_alloc(len: number): number;
  ck_free(ptr: number, len: number): void;
  ck_result_ptr(): number;
  ck_result_len(): number;
  ck_warm_up(n: number): number;
  ck_solve(n: number, ptr: number, len: number): number;
  ck_apply(n: number, ptr: number, len: number, movesPtr: number, movesLen: number): number;
  ck_scramble(n: number, seed: number): number;
  ck_sample(ptr: number, len: number, width: number, height: number, n: number): number;
  ck_classify(
    n: number,
    facesPtr: number,
    facesLen: number,
    samplesPtr: number,
    samplesLen: number,
    palettePtr: number,
  ): number;
}

export interface Classification {
  labels: Uint8Array;
  doubtful: boolean[];
}

const encoder = new TextEncoder();
const decoder = new TextDecoder();

export class Core {
  private constructor(private readonly x: CoreExports) {}

  static async load(url: string): Promise<Core> {
    const response = fetch(url);
    const { instance } = await WebAssembly.instantiateStreaming(response, {}).catch(async () => {
      // Algunos servidores no envían `application/wasm`: compilamos desde los bytes.
      const bytes = await (await fetch(url)).arrayBuffer();
      return WebAssembly.instantiate(bytes, {});
    });
    return new Core(instance.exports as unknown as CoreExports);
  }

  /** Copia los buffers a memoria del módulo, llama a `fn` y devuelve el resultado. */
  private call(inputs: Uint8Array[], fn: (ptrs: number[]) => number): Uint8Array {
    const ptrs = inputs.map((bytes) => {
      const ptr = this.x.ck_alloc(bytes.length);
      new Uint8Array(this.x.memory.buffer, ptr, bytes.length).set(bytes);
      return ptr;
    });
    try {
      const status = fn(ptrs);
      // La memoria puede haber crecido: se crea la vista después de la llamada.
      const out = new Uint8Array(this.x.memory.buffer, this.x.ck_result_ptr(), this.x.ck_result_len()).slice();
      if (status !== 0) throw new Error(decoder.decode(out));
      return out;
    } finally {
      ptrs.forEach((ptr, i) => this.x.ck_free(ptr, inputs[i].length));
    }
  }

  warmUp(n: number): void {
    this.x.ck_warm_up(n);
  }

  solve(n: number, facelets: Uint8Array): string[] {
    const out = this.call([facelets], ([p]) => this.x.ck_solve(n, p, facelets.length));
    const text = decoder.decode(out).trim();
    return text ? text.split(/\s+/) : [];
  }

  apply(n: number, facelets: Uint8Array, moves: string[]): Uint8Array {
    const text = encoder.encode(moves.join(' '));
    return this.call([facelets, text], ([p, m]) => this.x.ck_apply(n, p, facelets.length, m, text.length));
  }

  scramble(n: number, seed: number): string[] {
    const out = this.call([], () => this.x.ck_scramble(n, seed >>> 0));
    return decoder.decode(out).split(/\s+/).filter(Boolean);
  }

  sample(rgba: Uint8Array, width: number, height: number, n: number): Float32Array {
    const out = this.call([rgba], ([p]) => this.x.ck_sample(p, rgba.length, width, height, n));
    return new Float32Array(out.buffer, out.byteOffset, out.byteLength / 4).slice();
  }

  classify(n: number, faces: number[], samples: Float32Array, palette: Uint8Array): Classification {
    const f = Uint8Array.from(faces);
    const s = new Uint8Array(samples.buffer, samples.byteOffset, samples.byteLength);
    const out = this.call([f, s, palette], ([fp, sp, pp]) =>
      this.x.ck_classify(n, fp, f.length, sp, s.length, pp),
    );
    const count = out.length / 2;
    return {
      labels: out.slice(0, count),
      doubtful: Array.from(out.slice(count), (v) => v === 1),
    };
  }
}
