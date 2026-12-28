type Bytes = Uint8Array<ArrayBuffer>
type Engine = {
  overview(): string
  picture(asked: string): Bytes
  ask(asked: string): string
  attachment(place: number): Bytes
  act?(order: string, payload?: Bytes): string
  undo?(): string
  redo?(): string
  prepare?(): string
  unlock?(password: string): string
  save?(whole: boolean): [stamp: number, kept: number, bytes: Bytes]
  kept?(stamp: number): void
  export?(asked: string): Bytes
  split?(asked: string): Bytes[]
  compare?(name: string, bytes: Bytes): string
  merge?(bytes: Bytes): string
}
type Joiner = { add(name: string, bytes: Bytes, password?: string): number; join(): Bytes; free(): void }
type Glue = ((source: { module_or_path: Promise<Response> }) => Promise<unknown>) & {
  Engine: { open(...args: unknown[]): Engine }
  Joiner?: new () => Joiner
  tick?: (now: number, ahead: number) => void
}
type Order = { id: number; method: string; args: unknown[] }
type Hit = { page: number }

declare const wasm_bindgen: Glue

const SLICE_MS = 40
let engine: Engine | null = null
let looking = 0

const opened = (): Engine => {
  if (!engine) throw new Error('no file is open')
  return engine
}

const drawn = async (asked: unknown): Promise<ImageBitmap> => {
  const packed = opened().picture(JSON.stringify(asked))
  const size = new DataView(packed.buffer, packed.byteOffset, 8)
  const [width, height] = [size.getUint32(0, true), size.getUint32(4, true)]
  const pixels = new Uint8ClampedArray(packed.buffer, packed.byteOffset + 8, width * height * 4)
  return createImageBitmap(new ImageData(pixels, width, height))
}

const breath = (): Promise<void> =>
  new Promise((resolve) => {
    const channel = new MessageChannel()
    channel.port1.onmessage = () => {
      channel.port1.close()
      resolve()
    }
    channel.port2.postMessage(null)
  })

async function look(id: number, wish: { from: number; pages: number } & Record<string, unknown>): Promise<unknown> {
  looking = id
  let until = performance.now() + SLICE_MS
  let hits: Hit[] = []
  for (let step = 0; step < wish.pages; step += 1) {
    const page = (wish.from + step) % wish.pages
    const found = JSON.parse(opened().ask(JSON.stringify({ ...wish, page }))) as object[]
    hits.push(...found.map((hit) => ({ ...hit, page })))
    if (performance.now() < until && step + 1 < wish.pages) continue
    postMessage({ id, part: { hits, done: step + 1 } })
    hits = []
    await breath()
    if (looking !== id) return null
    until = performance.now() + SLICE_MS
  }
  return null
}

function joined(files: { name: string; bytes: Bytes }[]): Bytes {
  if (!wasm_bindgen.Joiner) throw new Error('this engine cannot combine')
  const joiner = new wasm_bindgen.Joiner()
  try {
    for (const { name, bytes } of files) joiner.add(name, bytes)
    return joiner.join()
  } finally {
    joiner.free()
  }
}

const PLAIN = new Set(['undo', 'redo', 'prepare', 'unlock', 'compare', 'overview', 'merge'])

function handle(id: number, method: string, args: unknown[]): unknown {
  wasm_bindgen.tick?.(Math.floor(Date.now() / 1000), -new Date().getTimezoneOffset() * 60)
  if (method === 'open') {
    engine = wasm_bindgen.Engine.open(...args)
    return JSON.parse(engine.overview())
  }
  if (method === 'join') return joined(args[0] as { name: string; bytes: Bytes }[])
  if (method === 'picture') return drawn(args[0])
  if (method === 'find') return look(id, args[0] as { from: number; pages: number })
  if (method === 'stop') return void (looking = 0)
  if (method === 'ask') return JSON.parse(opened().ask(JSON.stringify(args[0])))
  if (method === 'act') return JSON.parse(opened().act?.(JSON.stringify(args[0]), args[1] as Bytes | undefined) ?? 'null')
  const run = (opened() as Record<string, unknown>)[method] as ((...args: unknown[]) => unknown) | undefined
  if (!run) throw new Error(`the engine has no ${method}`)
  const value = run.apply(engine, args)
  return PLAIN.has(method) ? JSON.parse(value as string) : value
}

function carried(value: unknown): Transferable[] {
  if (value instanceof Uint8Array) return [value.buffer as ArrayBuffer]
  if (value instanceof ImageBitmap) return [value]
  if (Array.isArray(value)) return value.filter((part) => part instanceof Uint8Array).map(({ buffer }) => buffer as ArrayBuffer)
  return []
}

function report(id: number, cause: unknown): void {
  const crashed = cause instanceof WebAssembly.RuntimeError || cause instanceof RangeError
  postMessage({ id, error: cause instanceof Error ? cause.message : String(cause), crashed })
}

async function answer({ id, method, args }: Order): Promise<void> {
  try {
    const value = method === 'start' ? void (await wasm_bindgen({ module_or_path: fetch(args[0] as string) })) : await handle(id, method, args)
    postMessage({ id, value }, { transfer: carried(value) })
  } catch (cause) {
    report(id, cause)
  }
}

onmessage = ({ data }: MessageEvent<Order>) => void answer(data)
