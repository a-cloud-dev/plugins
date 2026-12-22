declare module '@/generated/editor/document/acloud_editor_wasm.js' {
  export class Session {
    static open(kind: string, name: string, bytes: Uint8Array): Session
    run(id: string, params: string): string
    runRemote(id: string, params: string): string
    setHistoryMode(mode: string): void
    setAuthor(author: string): void
    setAuthorName(name: string): void
    setAutocorrect(on: boolean): void
    anchoredParams(params: string): string
    applyCommitted(op: string): string
    applyPending(op: string): string
    rewindPending(): string
    commands(): string
    view(query: string): string
    tile(query: string): { width: number; height: number; rgba: Uint8Array }
    state(): string
    save(format: string): Uint8Array<ArrayBuffer>
    undo(): string
    redo(): string
    runRemote(id: string, params: string): string
    setHistoryMode(mode: 'coalesce' | 'perRun'): void
    setAuthor(author: string): void
    setAuthorName(name: string): void
    anchoredParams(params: string): string
    applyCommitted(op: string): string
    setAutocorrect(on: boolean): void
    free(): void
  }
  export function addFont(bytes: Uint8Array): number
  export function initSync(input: { module: Uint8Array | ArrayBuffer }): unknown
  export default function init(input?: { module_or_path: string | URL | ArrayBuffer | Uint8Array } | string | URL): Promise<unknown>
}

declare module '@/generated/editor/document/acloud_editor_wasm_bg.wasm?url' {
  const url: string
  export default url
}

declare module '@/generated/editor/document/worker-handler.js' {
  export type WorkerRequest = { id: number; method: string; args?: unknown }
  export type WorkerResponse = { id: number; ok: true; result: unknown } | { id: number; ok: false; error: string; trapped: boolean }
  export type Handled = { response: WorkerResponse; transfer: ArrayBuffer[] }
  export function createHandler(glue: unknown): (request: WorkerRequest) => Promise<Handled>
}

declare module '@/generated/editor/spreadsheet/acloud_editor_wasm.js' {
  export class Session {
    static open(kind: string, name: string, bytes: Uint8Array): Session
    run(id: string, params: string): string
    commands(): string
    view(query: string): string
    tile(query: string): { width: number; height: number; rgba: Uint8Array }
    state(): string
    save(format: string): Uint8Array<ArrayBuffer>
    undo(): string
    redo(): string
    runRemote(id: string, params: string): string
    setHistoryMode(mode: 'coalesce' | 'perRun'): void
    setAuthor(author: string): void
    setAuthorName(name: string): void
    anchoredParams(params: string): string
    applyCommitted(op: string): string
    setAutocorrect(on: boolean): void
    free(): void
  }
  export default function init(input?: { module_or_path: string | URL | ArrayBuffer | Uint8Array } | string | URL): Promise<unknown>
}

declare module '@/generated/editor/spreadsheet/acloud_editor_wasm_bg.wasm?url' {
  const url: string
  export default url
}

declare module '@/generated/editor/presentation/acloud_editor_wasm.js' {
  export class Session {
    static open(kind: string, name: string, bytes: Uint8Array): Session
    run(id: string, params: string): string
    commands(): string
    view(query: string): string
    tile(query: string): { width: number; height: number; rgba: Uint8Array }
    state(): string
    save(format: string): Uint8Array<ArrayBuffer>
    undo(): string
    redo(): string
    runRemote(id: string, params: string): string
    setHistoryMode(mode: 'coalesce' | 'perRun'): void
    setAuthor(author: string): void
    setAuthorName(name: string): void
    anchoredParams(params: string): string
    applyCommitted(op: string): string
    setAutocorrect(on: boolean): void
    free(): void
  }
  export function addFont(bytes: Uint8Array): number
  export default function init(input?: { module_or_path: string | URL | ArrayBuffer | Uint8Array } | string | URL): Promise<unknown>
}

declare module '@/generated/editor/presentation/acloud_editor_wasm_bg.wasm?url' {
  const url: string
  export default url
}
