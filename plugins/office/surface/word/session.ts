import type { Engine } from '../../../../kit/shared/surface/engine.ts'
import { Wardrobe } from '../core/fonts.ts'
import { Session, type Params, type Request } from '../core/session.ts'
import { Writing } from '../core/typing.ts'
import type { Words } from '../core/words.ts'
import type { Data } from '../ui/DataGrid.tsx'
import type { Section, Shown, TableState } from './model.ts'

export type Band = readonly [page: number, top: number, bottom: number]
export type Box = readonly [page: number, x: number, y: number, w: number, h: number]
export type Framed = { page: number; x: number; y: number; w: number; h: number; size: readonly [width: number, height: number]; text: boolean }
export type Chart = Data & { type: string; title: string | null; legend: string | null; dataLabels: boolean }
export type Held = { size: readonly [width: number, height: number]; alt: string; decorative: boolean; chart: Chart | null }

export type View = {
  revision: number
  changed: readonly Band[] | null
  pages: readonly (readonly [number, number])[]
  caret: readonly [page: number, x: number, top: number, height: number] | null
  marked: readonly Box[]
  object: Framed | null
  also: readonly Box[]
  held: Held | null
  empty: boolean
  flows: boolean
  story: 'body' | 'header' | 'note' | 'box'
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

export type TabKind = 'left' | 'center' | 'right' | 'decimal' | 'bar' | 'clear'
export type TabLeader = 'none' | 'dot' | 'hyphen' | 'underscore' | 'middleDot'
export type TabStop = { pos: number; align: TabKind; leader: TabLeader }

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
  tabs: readonly TabStop[]
  numbering: { num: number; level: number } | null
}

export type Counted = { words: number; selected: number }
export type Mail = { kind: string; fields: readonly string[]; records: number; of: number; record: number; preview: boolean; highlight: boolean }
export type Status = Counted & { mail: Mail | null; protection: string | null; cover: boolean; accent: string; inkHidden: boolean; marks: boolean; tracking: boolean; paragraph: Paragraph | null; rowHeight: number | null; link: string | null }

export type WordState = {
  view: View
  look: Look
  disabled: ReadonlySet<string>
  status: Status
  refused: string | null
  section: Section | null
  table: TableState | null
  shown: Shown
}

const COUNT_MS = 300
const EMPTY: View = { revision: 0, changed: null, pages: [], caret: null, marked: [], object: null, also: [], held: null, empty: true, flows: false, story: 'body', undo: null, redo: null, dirty: false }

const FIRST: WordState = {
  view: EMPTY,
  look: {},
  disabled: new Set(),
  status: { mail: null, protection: null, cover: false, accent: '2F62C9', inkHidden: false, words: 0, selected: 0, marks: false, tracking: false, paragraph: null, rowHeight: null, link: null },
  refused: null,
  section: null,
  table: null,
  shown: { mode: 'print', tableGridlines: false },
}

const KNOWN: readonly (readonly [string, Words])[] = [
  ['the password is incorrect', ['The password is not right.', 'Das Kennwort stimmt nicht.']],
  ["type the document's password", ['Type the password first.', 'Gib zuerst das Kennwort ein.']],
  ['Merged cells are in the way', ['Merged cells are below, so nothing can move up. Split them first.', 'Darunter sind verbundene Zellen, deshalb kann nichts nach oben rücken. Teile sie zuerst.']],
  ['no comment here', ['Click into a text with a comment first.', 'Klicke zuerst in einen Text mit einem Kommentar.']],
  ['no such object', ['There are no objects in this document.', 'In diesem Dokument gibt es keine Objekte.']],
]

export class WordSession extends Session<WordState> {
  private writing = new Writing((text) => this.send('text.insert', { text }), () => this.send('office.rest', {}))
  private counting: ReturnType<typeof setTimeout> | null = null

  constructor(engine: Engine, requested: (request: Request) => void) {
    super(engine, requested, FIRST)
    this.wardrobe = new Wardrobe(engine)
    this.reads = true
  }

  override run(id: string, params: Params = {}): Promise<unknown> {
    void this.writing.flush()
    return this.send(id, params)
  }

  async made(id: string, params: Params, name: string): Promise<Uint8Array<ArrayBuffer>> {
    await this.writing.flush()
    return this.engine.call('made', id, JSON.stringify(params), name)
  }

  async wholePicture(width: number, height: number): Promise<ImageData | null> {
    const pixels = await this.engine.call<Uint8Array<ArrayBuffer>>('wholePicture', width, height)
    return pixels.length === width * height * 4 ? new ImageData(new Uint8ClampedArray(pixels.buffer, pixels.byteOffset, pixels.length), width, height) : null
  }

  protected override reason(text: string): Words {
    if (/protected|only comments are allowed/i.test(text)) return ['This document is protected. You can stop that under Review, Restrict editing.', 'Dieses Dokument ist geschützt. Aufheben kannst du das unter Überprüfen, Bearbeitung einschränken.']
    return KNOWN.find(([part]) => text.includes(part))?.[1] ?? super.reason(text)
  }

  type(text: string): void {
    this.writing.type(text)
  }

  override sign(name: string): void {
    super.sign(name)
    void this.run('file.setAuthor', { name })
  }

  protected override async rest(): Promise<void> {
    const [look, off, status] = await Promise.all([this.ask<Look>('format.state'), this.engine.call<string[]>('disabled'), this.engine.call<Omit<Status, keyof Counted>>('status')])
    const disabled = new Set(off)
    const [section, shown, table] = await Promise.all([this.ask<Section>('layout.section'), this.ask<Shown>('view.state'), disabled.has('table.deleteTable') ? null : this.ask<TableState>('table.properties')])
    const { words, selected } = this.store.get().status
    this.store.set({ look: look ?? {}, disabled, status: { ...status, words, selected }, section, table, shown: shown ?? this.store.get().shown })
    this.count()
  }

  private count(): void {
    if (this.counting) clearTimeout(this.counting)
    this.counting = setTimeout(async () => {
      const counted = await this.engine.call<Counted>('words')
      this.store.set({ status: { ...this.store.get().status, ...counted } })
    }, COUNT_MS)
  }
}
