// Web worker: carga el núcleo WASM y atiende peticiones sin bloquear la interfaz.
// La primera solución de cada tamaño genera tablas (≈1 s), por eso vive aquí.
import { Core } from './wasm';
import type { RequestMessage, Requests, RequestType, ResponseMessage } from './protocol';

// Tipado mínimo del ámbito del worker (las libs «dom» y «webworker» no conviven).
const scope = self as unknown as {
  onmessage: ((event: MessageEvent<RequestMessage>) => void) | null;
  postMessage(message: ResponseMessage): void;
};

let corePromise: Promise<Core> | null = null;
const getCore = () => (corePromise ??= Core.load('/wasm/cubikleto_core.wasm'));

type Handler<T extends RequestType> = (core: Core, args: Requests[T]['args']) => Requests[T]['result'];

const handlers: { [T in RequestType]: Handler<T> } = {
  warmUp(core, { n }) {
    core.warmUp(n);
    return null;
  },
  solve(core, { n, facelets }) {
    const start = Uint8Array.from(facelets);
    const moves = core.solve(n, start);
    // Estado tras cada giro, para poder saltar a cualquier paso al instante.
    const states: number[][] = [facelets];
    let current: Uint8Array = start;
    for (const move of moves) {
      current = core.apply(n, current, [move]);
      states.push(Array.from(current));
    }
    return { moves, states };
  },
  scramble(core, { n }) {
    const seed = crypto.getRandomValues(new Uint32Array(1))[0];
    const moves = core.scramble(n, seed);
    const solved = Uint8Array.from({ length: 6 * n * n }, (_, i) => Math.floor(i / (n * n)));
    return { moves, facelets: Array.from(core.apply(n, solved, moves)) };
  },
  apply(core, { n, facelets, moves }) {
    return Array.from(core.apply(n, Uint8Array.from(facelets), moves));
  },
  sample(core, { rgba, width, height, n }) {
    const bytes = new Uint8Array(rgba.buffer, rgba.byteOffset, rgba.byteLength);
    return Array.from(core.sample(bytes, width, height, n));
  },
  classify(core, { n, faces, samples, palette }) {
    const res = core.classify(n, faces, Float32Array.from(samples), Uint8Array.from(palette));
    return { labels: Array.from(res.labels), doubtful: res.doubtful };
  },
};

scope.onmessage = async (event: MessageEvent<RequestMessage>) => {
  const { id, type, args } = event.data;
  let response: ResponseMessage;
  try {
    const core = await getCore();
    const handler = handlers[type] as Handler<typeof type>;
    response = { id, ok: true, result: handler(core, args as never) };
  } catch (error) {
    response = { id, ok: false, error: error instanceof Error ? error.message : String(error) };
  }
  scope.postMessage(response);
};
