type Method = (...args: unknown[]) => unknown
type Instance = Record<string, Method>
type Class = { open: (name: string, bytes: Uint8Array, password?: string) => Instance }
type Glue = ((source: { module_or_path: Response | Promise<Response> }) => Promise<unknown>) & { Engine: Class; addFont?: (bytes: Uint8Array) => number }

type Order = { id: number; method: string; args: unknown[] }

declare const wasm_bindgen: Glue

type Opening = [string, Uint8Array, string?]

let engine: Instance | null = null
let first: Opening | null = null

function parsed(value: unknown): unknown {
  return typeof value === 'string' ? JSON.parse(value) : value
}

function ran(engine: Instance, args: unknown[]): object {
  const answer = parsed(engine.run?.(...args)) as { ok?: object; error?: string }
  if (answer.error !== undefined) throw new Error(answer.error)
  return answer.ok ?? {}
}

function losses(name: unknown): unknown {
  if (!first) throw new Error('no file is open')
  const [, bytes] = first
  const fresh = wasm_bindgen.Engine.open(...first)
  try {
    return parsed(fresh.losses?.(name, bytes))
  } finally {
    fresh.free?.()
    first = null
  }
}

function handle(method: string, args: unknown[]): unknown {
  if (method === 'open') {
    first = args as Opening
    engine = wasm_bindgen.Engine.open(...first)
    return null
  }
  if (method === 'addFont') return wasm_bindgen.addFont?.(args[0] as Uint8Array)
  if (method === 'losses') return losses(args[0])
  if (!engine) throw new Error('no file is open')
  if (method === 'act') {
    return { ...ran(engine, args), view: parsed(engine.view?.()) }
  }
  if (method === 'run') return ran(engine, args)
  const run = engine[method]
  if (!run) throw new Error(`the engine has no ${method}`)
  return parsed(run.apply(engine, args))
}

function report(id: number, cause: unknown): void {
  const crashed = cause instanceof WebAssembly.RuntimeError || cause instanceof RangeError
  postMessage({ id, error: cause instanceof Error ? cause.message : String(cause), crashed })
}

async function start(id: number, address: string): Promise<void> {
  await wasm_bindgen({ module_or_path: fetch(address) })
  postMessage({ id, value: null })
}

onmessage = ({ data }: MessageEvent<Order>) => {
  const { id, method, args } = data
  if (method === 'start') {
    start(id, args[0] as string).catch((cause: unknown) => report(id, cause))
    return
  }
  try {
    const value = handle(method, args)
    const parts = value instanceof Uint8Array ? [value.buffer] : []
    postMessage({ id, value }, { transfer: parts as Transferable[] })
  } catch (cause) {
    report(id, cause)
  }
}
