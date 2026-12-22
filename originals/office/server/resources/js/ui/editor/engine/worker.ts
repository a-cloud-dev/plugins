import type { EngineBackend, HistoryMode, RawTile } from './types'

type Request = { id: number; method: string; args?: object }

type Response = { id: number; ok: true; result: unknown } | { id: number; ok: false; error: string; trapped: boolean }

export type WorkerLike = {
  postMessage: (message: Request) => void
  addEventListener: (type: 'message', listener: (event: MessageEvent<Response>) => void) => void
  terminate?: () => void
}

export class EngineFailure extends Error {
  constructor(message: string, readonly trapped: boolean) {
    super(message)
  }
}

type Waiting = { resolve: (value: unknown) => void; reject: (cause: EngineFailure) => void }

export class WorkerBackend {
  private next = 1
  private waiting = new Map<number, Waiting>()

  constructor(private worker: WorkerLike) {
    worker.addEventListener('message', (event) => this.receive(event.data))
  }

  private receive(response: Response): void {
    const waiting = this.waiting.get(response.id)
    if (!waiting) return
    this.waiting.delete(response.id)
    if (response.ok) waiting.resolve(response.result)
    else waiting.reject(new EngineFailure(response.error, response.trapped))
  }

  call(method: string, args?: object): Promise<unknown> {
    const id = this.next
    this.next += 1
    return new Promise((resolve, reject) => {
      this.waiting.set(id, { resolve, reject })
      this.worker.postMessage({ id, method, args })
    })
  }

  async init(module: string | Uint8Array, fontFiles: readonly Uint8Array[]): Promise<void> {
    await this.call('init', { module, fontFiles })
  }

  async open(kind: string, name: string, bytes: Uint8Array): Promise<void> {
    await this.call('open', { kind, name, bytes })
  }

  stop(): void {
    this.worker.terminate?.()
  }

  backend(): EngineBackend {
    const text = async (method: string, args?: object) => JSON.stringify(await this.call(method, args))
    return {
      run: (id, params) => text('run', { command: id, params: JSON.parse(params), origin: 'local' }),
      runRemote: (id, params) => text('run', { command: id, params: JSON.parse(params), origin: 'remote' }),
      commands: () => text('commands'),
      view: (query) => text('view', { query: JSON.parse(query) }),
      tile: async (query): Promise<RawTile> => {
        const found = await this.call('tile', { query: JSON.parse(query) })
        return isTile(found) ? found : { width: 0, height: 0, rgba: new Uint8Array() }
      },
      state: () => text('state'),
      save: async (format) => {
        const bytes = await this.call('save', { format })
        return bytes instanceof Uint8Array ? bytes : new Uint8Array()
      },
      undo: () => text('undo'),
      redo: () => text('redo'),
      setHistoryMode: async (mode: HistoryMode) => void (await this.call('setHistoryMode', { mode })),
      setAuthor: async (author) => void (await this.call('setAuthor', { author })),
      setAuthorName: async (name) => void (await this.call('setAuthorName', { name })),
      anchoredParams: (params) => text('anchoredParams', { params: JSON.parse(params) }),
      applyCommitted: (op) => text('applyCommitted', { op: JSON.parse(op) }),
      applyPending: (op) => text('applyPending', { op: JSON.parse(op) }),
      rewindPending: () => text('rewindPending'),
      setAutocorrect: async (on) => void (await this.call('setAutocorrect', { on })),
      recover: async () => {
        const found = await this.call('recover')
        const replayed = typeof found === 'object' && found !== null && 'replayed' in found && typeof found.replayed === 'number' ? found.replayed : 0
        return { replayed }
      },
    }
  }
}

function isTile(value: unknown): value is RawTile {
  return typeof value === 'object' && value !== null && 'width' in value && 'height' in value && 'rgba' in value && value.rgba instanceof Uint8Array
}
