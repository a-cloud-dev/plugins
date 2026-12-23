export type Args = readonly unknown[]

export class EngineError extends Error {
  constructor(
    message: string,
    readonly crashed: boolean,
  ) {
    super(message)
  }
}

type Waiting = { resolve: (value: unknown) => void; reject: (cause: Error) => void; part?: (part: unknown) => void }
type Reply = { id: number; value?: unknown; part?: unknown; error?: string; crashed?: boolean }

export class Engine {
  private waiting = new Map<number, Waiting>()
  private next = 1
  private stopped = false

  private constructor(
    private worker: Worker,
    private crashed: () => void,
  ) {
    worker.onmessage = ({ data }: MessageEvent<Reply>) => this.settle(data)
    worker.onerror = () => this.fail('the engine stopped')
  }

  static async start(name: string, assets: string, crashed: () => void): Promise<Engine> {
    const answer = await fetch(new URL(`${name}.js`, assets))
    if (!answer.ok) throw new EngineError('the engine did not load', false)
    const address = URL.createObjectURL(new Blob([await answer.text()], { type: 'text/javascript' }))
    const engine = new Engine(new Worker(address), crashed)
    await engine.call('start', new URL(`${name}.wasm`, assets).href)
    URL.revokeObjectURL(address)
    return engine
  }

  call<T>(method: string, ...args: Args): Promise<T> {
    if (this.stopped) return Promise.reject(new EngineError('the engine stopped', true))
    const id = this.next++
    return new Promise<T>((resolve, reject) => {
      this.waiting.set(id, { resolve: resolve as (value: unknown) => void, reject })
      this.worker.postMessage({ id, method, args })
    })
  }

  each<T>(method: string, part: (part: T) => void, ...args: Args): Promise<unknown> {
    const id = this.next
    const all = this.call(method, ...args)
    const waiting = this.waiting.get(id)
    if (waiting) waiting.part = part as (part: unknown) => void
    return all
  }

  stop(): void {
    this.stopped = true
    this.worker.terminate()
    this.drop('the engine stopped')
  }

  private settle({ id, value, part, error, crashed }: Reply): void {
    const waiting = this.waiting.get(id)
    if (part !== undefined) return waiting?.part?.(part)
    this.waiting.delete(id)
    if (error === undefined) return waiting?.resolve(value)
    waiting?.reject(new EngineError(error, crashed === true))
    if (crashed) this.fail(error)
  }

  private fail(reason: string): void {
    if (this.stopped) return
    this.stopped = true
    this.worker.terminate()
    this.drop(reason)
    this.crashed()
  }

  private drop(reason: string): void {
    for (const { reject } of this.waiting.values()) reject(new EngineError(reason, true))
    this.waiting.clear()
  }
}
