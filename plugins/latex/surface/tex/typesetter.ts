import type { SurfaceArea } from '@a-cloud/ui/surface'
import type { Text } from '@codemirror/state'
import { isRecord, text } from '../core/fields.ts'
import { Pantry, type Marks, type Stock } from './pantry.ts'
import { Engine, EngineError } from '../../../../kit/shared/surface/engine.ts'

export type Outcome = {
  pdf?: Uint8Array<ArrayBuffer>
  log: string
  helpers: { helper: string; said: string; failed: boolean }[]
  passes: number
  isDone: boolean
  hasFailed: boolean
}
export type Spot = { page: number; x: number; y: number; width: number; height: number }
export type Line = { path: string; line: number }
export type Source = { path: string; blob: string } | { path: string; text: Text }
export type Order = { main: string; format: 'pdflatex' | 'xelatex'; isDraft: boolean; stopsAtFirst: boolean; isFirst?: boolean }

export type Loading = { loaded: number; total: number }
export type Told = { step: string } | { load: Loading } | { pdf: Uint8Array<ArrayBuffer> }

const REST_MS = 10_000
const SMALL_GB = 4

const memoryOf = (device: object): number | null => ('deviceMemory' in device && typeof device.deviceMemory === 'number' ? device.deviceMemory : null)

function isSmall(): boolean {
  const memory = memoryOf(navigator)
  return memory === null ? matchMedia('(pointer: coarse)').matches : memory <= SMALL_GB
}

const encoder = new TextEncoder()

function outcomeOf(value: unknown): Outcome {
  const held = isRecord(value) ? value : {}
  const { pdf, passes, helpers } = held
  const said = Array.isArray(helpers) ? helpers.filter(isRecord) : []
  return {
    ...(pdf instanceof Uint8Array ? { pdf: new Uint8Array(pdf) } : {}),
    log: text(held.log),
    helpers: said.map((one) => ({ helper: text(one.helper), said: text(one.said), failed: one.failed === true })),
    passes: typeof passes === 'number' ? passes : 0,
    isDone: held.isDone === true,
    hasFailed: held.hasFailed === true,
  }
}

function marksOf(value: unknown): Marks {
  const held = Object.entries(isRecord(value) ? value : {})
  return new Map(held.flatMap(([name, one]) => (Array.isArray(one) ? [[name, { size: Number(one[0]), mark: String(one[1]) }]] : [])))
}

function toldBy(part: unknown): Told {
  if (!isRecord(part)) return { step: text(part) }
  const { pdf, loaded, total } = part
  if (pdf instanceof Uint8Array) return { pdf: new Uint8Array(pdf) }
  return { load: { loaded: Number(loaded), total: Number(total) } }
}

export class Typesetter {
  private readonly surface: SurfaceArea
  private readonly pantry: Pantry
  private marks: Marks = new Map()
  private listed = ''
  private engine: Promise<Engine> | null = null
  private there = new Map<string, Text | string>()
  private rested: unknown = null
  private uses = 0

  constructor(surface: SurfaceArea, project: string) {
    this.surface = surface
    this.pantry = new Pantry(surface.store, project)
  }

  private started(): Promise<Engine> {
    if (this.engine) return this.engine
    this.there = new Map()
    const made = this.fresh(() => this.forget(made))
    made.catch(() => this.forget(made))
    this.engine = made
    return made
  }

  private async fresh(crashed: () => void): Promise<Engine> {
    const engine = await Engine.start('tex', this.surface.assets, crashed, ['json'])
    this.marks = marksOf(await engine.call('marks'))
    const stock = await this.pantry.take(this.marks)
    if (stock.length > 0) await engine.call('hold', stock)
    if (this.rested !== null) await engine.call('resume', this.rested)
    this.rested = null
    return engine
  }

  private async stored(engine: Engine): Promise<void> {
    const { used, fresh } = await engine.call<{ used: string[]; fresh: Stock }>('fetched')
    const list = used.join(' ')
    if (fresh.length > 0 || list !== this.listed) await this.pantry.keep(this.marks, used, fresh)
    this.listed = list
  }

  private async rest(): Promise<void> {
    if (!isSmall()) return
    const { uses, engine } = this
    await new Promise((resolve) => setTimeout(resolve, REST_MS))
    if (!engine || uses !== this.uses || this.engine !== engine) return
    const running = await engine
    const rested = await running.call('kept')
    if (uses !== this.uses || this.engine !== engine) return
    this.rested = rested
    this.engine = null
    running.stop()
  }

  private forget(engine: Promise<Engine>): void {
    if (this.engine === engine) this.engine = null
  }

  prepare(): void {
    void this.started().catch(() => undefined)
  }

  stop(): void {
    const running = this.engine
    this.engine = null
    this.rested = null
    void running?.then((engine) => engine.stop()).catch(() => undefined)
  }

  async typeset(sources: readonly Source[], order: Order, isFresh: boolean, tell: (told: Told) => void): Promise<Outcome> {
    this.uses += 1
    const engine = await this.started()
    await this.bring(engine, sources)
    if (isFresh) await engine.call('clear')
    const outcome = outcomeOf(await engine.each<unknown>('typeset', (part) => tell(toldBy(part)), order))
    void this.stored(engine).then(() => this.rest()).catch(() => undefined)
    return outcome
  }

  private async bring(engine: Engine, sources: readonly Source[]): Promise<void> {
    const files: [string, Uint8Array][] = []
    for (const source of sources) {
      const now = 'text' in source ? source.text : source.blob
      if (this.there.get(source.path) === now) continue
      const bytes = 'text' in source ? encoder.encode(source.text.toString()) : new Uint8Array(await this.surface.read(source.blob))
      files.push([source.path, bytes])
      this.there.set(source.path, now)
    }
    const paths = new Set(sources.map(({ path }) => path))
    const gone = [...this.there.keys()].filter((path) => !paths.has(path))
    for (const path of gone) this.there.delete(path)
    if (files.length > 0 || gone.length > 0) await engine.call('put', files, gone)
  }

  async spots(path: string, line: number): Promise<Spot[]> {
    return (await this.ask<Spot[]>('spots', path, line)) ?? []
  }

  lists(): Promise<[string, Uint8Array][] | null> {
    return this.ask<[string, Uint8Array][]>('lists')
  }

  made(): Promise<[string, Uint8Array][] | null> {
    return this.ask<[string, Uint8Array][]>('made')
  }

  line(page: number, x: number, y: number): Promise<Line | null> {
    return this.ask<Line | null>('line', page, x, y)
  }

  private async ask<Answer>(method: string, ...args: unknown[]): Promise<Answer | null> {
    if (!this.engine && this.rested === null) return null
    this.uses += 1
    try {
      const answer = await (await this.started()).call<Answer>(method, ...args)
      void this.rest().catch(() => undefined)
      return answer
    } catch {
      return null
    }
  }
}

export const wasShort = (cause: unknown): boolean => cause instanceof EngineError && cause.message === 'memory'
export const wasStopped = (cause: unknown): boolean => cause instanceof EngineError && cause.crashed
