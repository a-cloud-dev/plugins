import type { Command } from '../core/keys.ts'
import { Keymap } from '../core/keys.ts'
import { Engine } from '../core/engine.ts'
import { Store } from '../core/store.ts'
import type { Section, Shown, TableState } from './model.ts'

export type Params = Record<string, unknown>
export type Band = readonly [page: number, top: number, bottom: number]
export type Box = readonly [page: number, x: number, y: number, w: number, h: number]
export type Framed = { page: number; x: number; y: number; w: number; h: number; text: boolean }

export type View = {
  revision: number
  changed: readonly Band[] | null
  pages: readonly (readonly [number, number])[]
  caret: readonly [page: number, x: number, top: number, height: number] | null
  marked: readonly Box[]
  object: Framed | null
  empty: boolean
  story: 'body' | 'part'
  undo: string | null
  redo: string | null
  dirty: boolean
}

export type Look = {
  font?: string | null
  size?: number | null
  bold?: boolean
  italic?: boolean
  underline?: boolean
  strike?: boolean
  subscript?: boolean
  superscript?: boolean
  color?: string | null
  highlight?: string | null
  style?: string
  styleName?: string
} & Params

export type Paragraph = {
  align: string
  left: number
  right: number
  first: number
  before: number
  after: number
  lineSpacing: { rule: string; value: number }
  keepNext: boolean
  keepLines: boolean
  pageBreakBefore: boolean
  widowControl: boolean
  outline: number | null
  numbering: { num: number; level: number } | null
}

export type Status = { words: number; selected: number; marks: boolean; tracking: boolean; paragraph: Paragraph | null }

export type WordState = {
  view: View
  look: Look
  disabled: ReadonlySet<string>
  status: Status
  refused: string | null
  painting: boolean
  section: Section | null
  table: TableState | null
  shown: Shown
}

type Acted = { value: unknown; requests: readonly Request[]; view: View }
export type Request = { open?: string } & Params
type Listener = (view: View) => void

const EMPTY: View = { revision: 0, changed: null, pages: [], caret: null, marked: [], object: null, empty: true, story: 'body', undo: null, redo: null, dirty: false }
const REST_MS = 60

export class WordSession {
  readonly store = new Store<WordState>({ view: EMPTY, look: {}, disabled: new Set(), status: { words: 0, selected: 0, marks: false, tracking: false, paragraph: null }, refused: null, painting: false, section: null, table: null, shown: { mode: 'print', tableGridlines: false } })
  commands: ReadonlyMap<string, Command> = new Map()
  keys = new Keymap([])
  private painters = new Set<Listener>()
  private typed = ''
  private typing = false
  private resting: ReturnType<typeof setTimeout> | null = null

  constructor(
    readonly engine: Engine,
    private requested: (request: Request) => void,
  ) {}

  async open(name: string, bytes: ArrayBuffer, password?: string): Promise<void> {
    await this.engine.call('open', name, new Uint8Array(bytes), password)
    const list = await this.engine.call<Command[]>('commands')
    this.commands = new Map(list.map((command) => [command.id, command]))
    this.keys = new Keymap(list)
    this.show(await this.engine.call<View>('view'))
    await this.rest()
  }

  onView(listener: Listener): () => void {
    this.painters.add(listener)
    return () => void this.painters.delete(listener)
  }

  run(id: string, params: Params = {}): Promise<unknown> {
    void this.flush()
    return this.send(id, params)
  }

  private flush(): Promise<unknown> {
    const text = this.typed
    this.typed = ''
    return text ? this.send('text.insert', { text }) : Promise.resolve()
  }

  private async send(id: string, params: Params): Promise<unknown> {
    try {
      const { value, requests, view } = await this.engine.call<Acted>('act', id, JSON.stringify(params))
      this.show(view)
      requests.forEach(this.requested)
      return value
    } catch (cause) {
      this.store.set({ refused: cause instanceof Error ? cause.message : String(cause) })
      return undefined
    }
  }

  async ask<T>(id: string, params: Params = {}): Promise<T | null> {
    try {
      return (await this.engine.call<Acted>('run', id, JSON.stringify(params))).value as T
    } catch {
      return null
    }
  }

  type(text: string): void {
    this.typed += text
    if (!this.typing) void this.drain()
  }

  private async drain(): Promise<void> {
    this.typing = true
    while (this.typed) await this.flush()
    this.typing = false
  }

  private show(view: View): void {
    this.store.set({ view })
    for (const painter of this.painters) painter(view)
    if (this.resting) clearTimeout(this.resting)
    this.resting = setTimeout(() => void this.rest(), REST_MS)
  }

  private async rest(): Promise<void> {
    const [look, off, status] = await Promise.all([this.ask<Look>('format.state'), this.engine.call<string[]>('disabled'), this.engine.call<Status>('status')])
    const disabled = new Set(off)
    const [section, shown, table] = await Promise.all([this.ask<Section>('layout.section'), this.ask<Shown>('view.state'), disabled.has('table.deleteTable') ? null : this.ask<TableState>('table.properties')])
    this.store.set({ look: look ?? {}, disabled, status, section, table, shown: shown ?? this.store.get().shown })
  }
}
