import { Rest } from './rest.ts'

type Method = (...args: unknown[]) => unknown
type Instance = Record<string, Method>
type Class = { open: (name: string, bytes: Uint8Array, password?: string) => Instance }
type Glue = ((source: { module_or_path: WebAssembly.Module }) => Promise<unknown>) & { Engine: Class }

type Order = { id: number; method: string; args: unknown[] }

declare const wasm_bindgen: Glue

type Opening = [string, Uint8Array, string?]

const WHOLE: ReadonlySet<string> = new Set(['whole', 'losses'])

let engine: Instance | null = null
let first: Opening | null = null
let rest: Rest | null = null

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
  if (WHOLE.has(method)) return losses(args[0])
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

async function start(id: number, address: string, following: string): Promise<void> {
  const later = new Rest(following)
  const module = await WebAssembly.compileStreaming(fetch(address))
  const { instantiate } = WebAssembly
  Object.assign(WebAssembly, { instantiate: (_: unknown, imports: WebAssembly.Imports) => later.begin(module, imports) })
  await wasm_bindgen({ module_or_path: module })
  Object.assign(WebAssembly, { instantiate })
  rest = later
  postMessage({ id, value: null })
}

function answer({ id, method, args }: Order): void {
  try {
    const value = handle(method, args)
    const parts = value instanceof Uint8Array ? [value.buffer] : []
    postMessage({ id, value }, { transfer: parts as Transferable[] })
  } catch (cause) {
    report(id, cause)
  }
}

onmessage = ({ data }: MessageEvent<Order>) => {
  const { id, method, args } = data
  if (method === 'start') return void start(id, ...(args as [string, string])).catch((cause: unknown) => report(id, cause))
  if (WHOLE.has(method)) return void rest?.load().then(() => answer(data))
  answer(data)
}
