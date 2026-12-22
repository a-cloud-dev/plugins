export type WorkerRequest = { id: number; method: string; args?: unknown }

export type WorkerResponse = { id: number; ok: true; result: unknown } | { id: number; ok: false; error: string; trapped: boolean }

export type Handled = { response: WorkerResponse; transfer: ArrayBuffer[] }

export function createHandler(glue: unknown): (request: WorkerRequest) => Promise<Handled>
