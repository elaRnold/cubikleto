// Mensajes entre la página y el worker que ejecuta el núcleo en Rust.

export type Size = 3 | 4;

export interface Requests {
  warmUp: { args: { n: Size }; result: null };
  solve: { args: { n: Size; facelets: number[] }; result: { moves: string[]; states: number[][] } };
  scramble: { args: { n: Size }; result: { moves: string[]; facelets: number[] } };
  apply: { args: { n: Size; facelets: number[]; moves: string[] }; result: number[] };
  sample: {
    args: { rgba: Uint8ClampedArray; width: number; height: number; n: Size };
    result: number[];
  };
  classify: {
    args: { n: Size; faces: number[]; samples: number[]; palette: number[] };
    result: { labels: number[]; doubtful: boolean[] };
  };
}

export type RequestType = keyof Requests;

export interface RequestMessage<T extends RequestType = RequestType> {
  id: number;
  type: T;
  args: Requests[T]['args'];
}

export type ResponseMessage =
  | { id: number; ok: true; result: unknown }
  | { id: number; ok: false; error: string };
