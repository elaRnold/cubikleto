// Cliente del worker: convierte los mensajes en promesas tipadas.
import type { RequestMessage, Requests, RequestType, ResponseMessage } from './protocol';

let worker: Worker | null = null;
let nextId = 1;
const pending = new Map<number, { resolve: (v: unknown) => void; reject: (e: Error) => void }>();

function getWorker(): Worker {
  if (worker) return worker;
  worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module', name: 'cubikleto-core' });
  worker.onmessage = (event: MessageEvent<ResponseMessage>) => {
    const msg = event.data;
    const entry = pending.get(msg.id);
    if (!entry) return;
    pending.delete(msg.id);
    if (msg.ok) entry.resolve(msg.result);
    else entry.reject(new Error(msg.error));
  };
  worker.onerror = (event) => {
    const error = new Error(event.message || 'El solucionador se detuvo de forma inesperada.');
    pending.forEach(({ reject }) => reject(error));
    pending.clear();
  };
  return worker;
}

export function callCore<T extends RequestType>(
  type: T,
  args: Requests[T]['args'],
  transfer: Transferable[] = [],
): Promise<Requests[T]['result']> {
  const id = nextId++;
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve: resolve as (v: unknown) => void, reject });
    const message: RequestMessage<T> = { id, type, args };
    getWorker().postMessage(message, transfer);
  });
}
