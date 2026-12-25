import type { Engine } from '../core/engine.ts'
import { Wardrobe } from '../core/fonts.ts'
import { Session, type Params, type Request } from '../core/session.ts'
import { pieces } from '../core/typing.ts'
import type { Words } from '../core/words.ts'
import { refusal } from './refusals.ts'
import type { Status, View } from './types.ts'

export type SlidesState = { view: View; status: Status; disabled: ReadonlySet<string>; refused: string | null }

export type Mods = { shift: boolean; alt: boolean; cmd: boolean }
export type Press = { kind: 'down' | 'drag' | 'up' | 'move' | 'doubleClick' | 'tripleClick' | 'contextClick'; x: number; y: number; mods: Mods; tol: number; pressure?: number }

const FIRST: SlidesState = {
  view: {
    revision: 0, edits: 0, size: [960, 540], target: { kind: 'slides' }, slide: 0, picked: [], slides: [], shapes: [], text: null, cells: [], comments: [], guides: [],
    drawing: { tool: { kind: 'select' }, sticky: false, dragging: false, marquee: null, preview: null, guides: [], ink: [], path: [], sites: [], glue: null, painter: false, animationPainter: false },
    first: 1, undo: null, redo: null, dirty: false,
  },
  status: {
    format: { font: '', size: null, bold: false, italic: false, underline: false, strike: false, superscript: false, subscript: false, align: null, bullets: false, numbering: false, painter: false },
    ruler: null, colours: [], layout: null, transition: null, hidden: false, background: false, graphics: true, notes: '',
    show: { loopUntilEsc: false, showType: 'speaker', useTimings: true, withoutAnimation: false, range: null, customShow: null },
    footer: { date: false, dateText: '', footer: false, footerText: '', slideNumber: false, hideOnTitle: false },
    shape: null, count: 0,
  },
  disabled: new Set(),
  refused: null,
}

type Asked = { kind: string; id?: string; params?: Params; from?: number; text?: string } & Params

const wished = ({ kind, id, params, from }: Asked): Request => {
  if (kind === 'dialog' || kind === 'pane') return { open: `${kind}:${id}`, params }
  if (kind === 'startShow') return { open: 'startShow', params: { from } }
  return {}
}

const joins = (one: Press | undefined, two: Press): boolean => one?.kind === two.kind && (two.kind === 'drag' || two.kind === 'move')

export class SlidesSession extends Session<SlidesState> {
  private typed = ''
  private typing = false
  private presses: Press[] = []
  private turn: Promise<unknown> = Promise.resolve()
  private pressing: Promise<void> | null = null
  private pictures = new Map<string, Promise<ImageData | null>>()

  constructor(engine: Engine, requested: (request: Request) => void) {
    super(engine, (request) => requested(wished(request as Asked)), FIRST)
    this.wardrobe = new Wardrobe(engine)
    this.reads = true
  }

  override async open(name: string, bytes: ArrayBuffer, password?: string): Promise<void> {
    await super.open(name, bytes, password)
    await this.engine.call('speak', document.documentElement.lang)
  }

  override sign(name: string): void {
    super.sign(name)
    void this.engine.call('run', 'office.sign', JSON.stringify({ name }))
  }

  override async ask<T>(id: string, params: Params = {}): Promise<T | null> {
    const answer = await this.engine.call<{ ok?: { value: T } }>('ask', id, JSON.stringify(params)).catch(() => null)
    return answer?.ok?.value ?? null
  }

  override run(id: string, params: Params = {}): Promise<unknown> {
    void this.pointed()
    void this.flush()
    return this.send(id, params)
  }

  together(steps: readonly (readonly [id: string, params: Params])[]): Promise<unknown> {
    return this.run('office.together', { steps })
  }

  inTurn(step: (view: View) => unknown): Promise<unknown> {
    this.turn = this.turn.then(() => this.settled()).then(() => step(this.store.get().view))
    return this.turn
  }

  type(text: string): void {
    void this.pointed()
    this.typed += text
    if (!this.typing) void this.drain()
  }

  press(event: Press): Promise<void> {
    if (this.typed) void this.flush()
    if (joins(this.presses.at(-1), event)) this.presses.pop()
    this.presses.push(event)
    this.pressing ??= this.pressed()
    return this.pressing
  }

  picture(id: string, params: Params, area: readonly [number, number, number, number], width: number): Promise<ImageData | null> {
    const { revision, slide } = this.store.get().view
    const key = `${revision}:${slide}:${id}:${JSON.stringify(params)}:${area.join()}:${width}`
    const held = this.pictures.get(key)
    if (held) return held
    if (this.pictures.size > 300) this.pictures.clear()
    const drawn = this.drawn('tried', width, id, JSON.stringify(params), new Float64Array(area), Math.round(width))
    this.pictures.set(key, drawn)
    return drawn
  }

  async drawn(method: string, width: number, ...args: unknown[]): Promise<ImageData | null> {
    const pixels = await this.engine.call<Uint8Array<ArrayBuffer> | undefined>(method, ...args).catch(() => undefined)
    const wide = Math.round(width)
    if (!pixels?.length || pixels.length % (wide * 4)) return null
    return new ImageData(new Uint8ClampedArray(pixels.buffer), wide)
  }

  private async pressed(): Promise<void> {
    while (this.presses.length) await this.pointed()
    this.pressing = null
  }

  private async pointed(): Promise<void> {
    if (!this.presses.length) return
    const events = this.presses
    this.presses = []
    await this.send('office.point', { events })
  }

  private flush(): Promise<unknown> {
    const parts = pieces(this.typed)
    this.typed = ''
    return Promise.all(parts.map((text) => this.send('office.type', { text })))
  }

  private async drain(): Promise<void> {
    this.typing = true
    while (this.typed) await this.flush()
    this.typing = false
  }

  protected override reason(text: string): Words {
    return refusal(text)
  }

  protected async rest(): Promise<void> {
    const [off, status] = await Promise.all([this.engine.call<string[]>('disabled'), this.engine.call<Status>('status')])
    this.store.set({ disabled: new Set(off), status })
  }
}
