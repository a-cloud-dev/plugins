import { UNLOADED, type Loaded, type Loader, type Marks, type Stock } from './loader.ts'
import { toolsFrom } from './loading.ts'
import { Places } from './places.ts'
import type { Work } from './program.ts'
import { Desk, stemOf, type Early, type Kept, type Order } from './typeset.ts'

type Asked = { id: number; method: string; args: unknown[] }
type Held = { desk: Desk; places: Places; loader: Loader }

let held: Held | undefined
let queue: Promise<unknown> = Promise.resolve()

const desk = (): Held => {
  if (!held) throw new Error(UNLOADED)
  return held
}

type Rested = { desk: Kept; places: Work; stem: string }

type Methods = {
  start: (address: string) => Promise<void>
  put: (files: [string, Uint8Array][], gone: string[]) => void
  marks: () => Marks
  hold: (stock: Stock) => void
  fetched: () => { used: string[]; fresh: Stock }
  clear: () => void
  lists: () => [string, Uint8Array][]
  made: () => [string, Uint8Array][]
  kept: () => Rested
  resume: (rested: Rested) => void
  typeset: (order: Order) => Promise<unknown>
  spots: (path: string, line: number) => Promise<unknown>
  line: (page: number, x: number, y: number) => Promise<unknown>
}

function methods(tell: (part: string | Early | Loaded) => void): Methods {
  return {
    async start(address) {
      const { tools, loader } = await toolsFrom(address)
      held = { desk: new Desk(tools), places: new Places(tools), loader }
    },
    put: (files, gone) => desk().desk.put(new Map(files), gone),
    marks: () => desk().loader.marks,
    hold: (stock) => desk().loader.hold(stock),
    fetched: () => desk().loader.fetched(),
    clear: () => desk().desk.clear(),
    lists: () => desk().desk.lists,
    made: () => desk().desk.made,
    kept: () => ({ desk: desk().desk.kept, places: desk().places.kept, stem: desk().places.stem }),
    resume({ desk: kept, places, stem }) {
      desk().desk.resume(kept)
      desk().places.resume(stem, places)
    },
    async typeset(order) {
      const { desk: one, places, loader } = desk()
      loader.watch(tell)
      const { synctex, ...outcome } = await one.typeset(order, tell)
      if (outcome.pdf) places.hold(stemOf(order.main), synctex)
      return outcome
    },
    spots: (path, line) => desk().places.spots(path, line),
    line: (page, x, y) => desk().places.line(page, x, y),
  }
}

async function answered({ id, method, args }: Asked): Promise<void> {
  const known = new Map<string, unknown>(Object.entries(methods((part) => postMessage({ id, part }))))
  try {
    const asked = known.get(method)
    if (typeof asked !== 'function') throw new Error(`no method ${method}`)
    postMessage({ id, value: await asked(...args) })
  } catch (cause) {
    postMessage({ id, error: cause instanceof Error ? cause.message : String(cause) })
  }
}

addEventListener('message', ({ data }: MessageEvent<Asked>) => {
  queue = queue.then(() => answered(data))
})
