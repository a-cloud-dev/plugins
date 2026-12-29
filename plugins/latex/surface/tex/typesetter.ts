import type { SurfaceArea } from '@a-cloud/ui/surface'
import type { Text } from '@codemirror/state'
import { isRecord, text } from '../core/fields.ts'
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
export type Order = { main: string; format: 'pdflatex' | 'xelatex'; isDraft: boolean; stopsAtFirst: boolean }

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

export class Typesetter {
  private readonly surface: SurfaceArea
  private engine: Promise<Engine> | null = null
  private there = new Map<string, Text | string>()

  constructor(surface: SurfaceArea) {
    this.surface = surface
  }

  private started(): Promise<Engine> {
    if (this.engine) return this.engine
    this.there = new Map()
    const made = Engine.start('tex', this.surface.assets, () => this.forget(made), ['json'])
    made.catch(() => this.forget(made))
    this.engine = made
    return made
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
    void running?.then((engine) => engine.stop()).catch(() => undefined)
  }

  async typeset(sources: readonly Source[], order: Order, isFresh: boolean, tell: (step: string) => void): Promise<Outcome> {
    const engine = await this.started()
    await this.bring(engine, sources)
    if (isFresh) await engine.call('clear')
    return outcomeOf(await engine.each<string>('typeset', tell, order))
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

  line(page: number, x: number, y: number): Promise<Line | null> {
    return this.ask<Line | null>('line', page, x, y)
  }

  private async ask<Answer>(method: string, ...args: unknown[]): Promise<Answer | null> {
    if (!this.engine) return null
    try {
      return await (await this.engine).call<Answer>(method, ...args)
    } catch {
      return null
    }
  }
}

export const wasStopped = (cause: unknown): boolean => cause instanceof EngineError && cause.crashed
