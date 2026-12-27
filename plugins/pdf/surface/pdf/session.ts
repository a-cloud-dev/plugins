import { hindrancesOf, type Hindrance } from './archive.ts'
import { Engine } from '../../../../kit/shared/surface/engine.ts'
import { Drafts } from '../core/drafts.ts'
import { Store } from '../core/store.ts'
import { isProtected, isSigned, isWhole } from '../core/facts.ts'
import { signaturesOf, type Signed } from '../core/signatures.ts'
import { checkOf, type Check } from '../core/unchanged.ts'
import { Painter } from './painter.ts'
import type { Acted, Bytes, Chosen, Comment, Compared, Hit, Notice, Order, Spot, Standing, View } from './model.ts'
import { newestOf } from './model.ts'

export type State = { view: View; stamps: ReadonlyMap<number, number>; every: number; chosen: Chosen | null; editing: 'no' | 'loading' | 'yes'; refused: string | null; notices: Notice[]; crashed: boolean; lacking: boolean; working: number; asking: boolean; checks: readonly Check[] | null }
type Start = (name: 'view' | 'editor', crashed: () => void) => Promise<Engine>

const CLOSED: Standing = {
  changed: false,
  undo: false,
  redo: false,
  signed: false,
  readOnly: null,
  redactions: 0,
  allows: { change: false, comment: false, fill: false, arrange: false, extract: false, copy: false, print: false, protect: false },
  protected: null,
}

const messageOf = (cause: unknown): string => (cause instanceof Error ? cause.message : String(cause))

export class Session {
  readonly store: Store<State>
  readonly painter = new Painter((wish) => this.engine.call<ImageBitmap>('picture', { page: wish.page, scale: wish.scale, region: wish.region }))
  readonly drafts = new Drafts()
  private pending = new Set<Promise<unknown>>()
  private full: Promise<boolean> | null = null
  private spare: Promise<Engine> | null = null
  private merging: Promise<unknown> | null = null
  onChange: () => void = () => undefined
  onMerged: (was: readonly Comment[]) => void = () => undefined
  hasFields = false
  whole = true
  signed = false
  signatures: Signed[] = []
  guarded = false
  mayBreak: () => Promise<boolean> = () => Promise.resolve(true)

  private constructor(
    private engine: Engine,
    private start: Start,
    private file: { name: string; person: string; bytes: Bytes; password: string | undefined },
    view: View,
  ) {
    this.store = new Store<State>({ view, stamps: new Map(), every: 0, chosen: null, editing: 'no', refused: null, notices: [], crashed: false, lacking: false, working: 0, asking: false, checks: null })
  }

  static async open(start: Start, engine: Engine, file: { name: string; person: string; bytes: Bytes }, password?: string): Promise<Session> {
    const [whole, signed, guarded] = [isWhole(file.bytes), isSigned(file.bytes), isProtected(file.bytes)]
    const view = await engine.call<View>('open', file.bytes, password)
    const session = new Session(engine, start, { ...file, password }, { ...view, fields: [], ...(guarded ? { state: CLOSED } : {}) })
    session.whole = whole
    session.guarded = guarded
    session.look(file.bytes, signed)
    session.hasFields = view.fields.length > 0
    return session
  }

  private look(bytes: Bytes, signed: boolean): void {
    const found = signed ? signaturesOf(bytes, this.guarded) : []
    this.signed = signed
    this.signatures = found
    this.store.set({ checks: null })
    void Promise.all(found.map((one) => checkOf(bytes, one))).then((checks) => this.signatures === found && this.store.set({ checks }))
  }

  async warm(): Promise<void> {
    if (this.full || this.spare) return
    await this.load().catch(() => this.store.set({ lacking: true }))
  }

  private load(): Promise<Engine> {
    this.spare ??= this.start('editor', () => (this.full ? this.store.set({ crashed: true }) : (this.spare = null))).then(
      (engine) => (this.store.set({ lacking: false }), engine),
      (cause: unknown) => {
        this.spare = null
        throw cause
      },
    )
    return this.spare
  }

  ready(): Promise<boolean> {
    if (!this.full) {
      this.store.set({ editing: 'loading' })
      this.full = this.replace().catch((cause: unknown) => {
        this.full = null
        this.store.set({ editing: 'no' })
        this.refuse(cause)
        return false
      })
    }
    return this.full
  }

  private async replace(): Promise<boolean> {
    const engine = await this.load()
    const { name, bytes, password, person } = this.file
    const view = await engine.call<View>('open', name, bytes, password, person)
    const before = this.engine
    this.engine = engine
    this.file = { ...this.file, bytes: new Uint8Array(0) }
    this.store.set({ view, editing: 'yes' })
    before.stop()
    return true
  }

  act(wanted: Order | (() => Order | null), payload?: Bytes, refused: (cause: string) => void = this.refuse): Promise<Acted | null> {
    const isLate = typeof wanted === 'function'
    if (this.merging && !isLate && ('index' in wanted || 'block' in wanted)) return Promise.resolve((refused('meanwhile'), null))
    const run = async () => {
      if (!(await this.ready())) return null
      while (isLate && this.merging) await this.merging
      const order = isLate ? wanted() : wanted
      return order && this.change(() => this.engine.call<Acted>('act', order, payload), refused)
    }
    const acting = this.working(run).finally(() => this.pending.delete(acting))
    this.pending.add(acting)
    return acting
  }

  async replaceAll(query: Record<string, unknown>, done: (pages: number) => boolean): Promise<Acted | null> {
    if (!(await this.ready())) return null
    const pages = this.store.get().view.pages.length
    for (let page = 0; page < pages; page += 1) {
      if (!done(page)) return null
      const count = await this.engine.call<number>('ask', { ask: 'replacing', page, ...query }).catch((cause: unknown) => (this.refuse(cause), null))
      if (count === null) return null
    }
    return done(pages) ? this.act({ on: 'content', do: 'replace', ...query }) : null
  }

  async settled(): Promise<void> {
    await this.drafts.keep()
    while (this.pending.size > 0) await Promise.all(this.pending)
  }

  undo = (): Promise<Acted | null> => this.back('undo')
  redo = (): Promise<Acted | null> => this.back('redo')

  prepare = async (): Promise<Acted | null> => ((await this.ready()) ? this.change(() => this.engine.call<Acted>('prepare')) : null)

  unlock = async (password: string): Promise<void> => {
    if (!(await this.ready())) return
    await this.engine.call<View>('unlock', password).then((view) => this.store.set({ view }), this.refuse)
  }

  private async back(way: 'undo' | 'redo'): Promise<Acted | null> {
    if (!this.store.get().view.state?.[way]) return null
    return this.working(() => this.change(() => this.engine.call<Acted>(way)))
  }

  private async working<Made>(run: () => Promise<Made>): Promise<Made> {
    const count = (more: number) => this.store.set({ working: this.store.get().working + more })
    count(1)
    return run().finally(() => count(-1))
  }

  private async change(run: () => Promise<Acted>, refused: (cause: string) => void = this.refuse): Promise<Acted | null> {
    if (this.signed) {
      this.store.set({ asking: true })
      const may = await this.mayBreak().finally(() => this.store.set({ asking: false }))
      if (!may) return null
      this.signed = false
    }
    try {
      const acted = await run()
      const { stamps, every, view } = this.store.get()
      if (!acted.changed) {
        this.store.set({ view: acted.view, notices: acted.notices })
        return acted
      }
      const marked = new Map(stamps)
      for (const page of acted.redraw ?? []) marked.set(page, (marked.get(page) ?? 0) + 1)
      const moved = acted.redraw === null || acted.view.pages.length !== view.pages.length
      if (moved) this.painter.clear()
      this.store.set({ view: acted.view, notices: acted.notices, stamps: marked, every: moved ? every + 1 : every, chosen: null })
      this.onChange()
      return acted
    } catch (cause) {
      refused(messageOf(cause))
      return null
    }
  }

  async merge(bytes: Bytes): Promise<boolean> {
    await this.drafts.quiet()
    return this.taken(bytes).finally(() => (this.merging = null))
  }

  private async taken(bytes: Bytes): Promise<boolean> {
    try {
      const view = await (this.full ? this.together(bytes) : this.reopened(bytes))
      if (!view) return false
      const was = this.store.get().view.comments
      this.look(bytes, isSigned(bytes))
      this.painter.clear()
      this.store.set({ view, every: this.store.get().every + 1, chosen: null, notices: [] })
      this.onMerged(was)
      return true
    } catch {
      return false
    }
  }

  private async together(bytes: Bytes): Promise<View | null> {
    if (!(await this.full)) return null
    while (this.pending.size > 0) await Promise.all(this.pending)
    const merged = this.engine.call<Acted>('merge', bytes)
    this.merging = merged.catch(() => null)
    return (await merged).view
  }

  private async reopened(bytes: Bytes): Promise<View> {
    const view = await this.engine.call<View>('open', bytes, this.file.password)
    this.file = { ...this.file, bytes }
    return { ...view, fields: [], ...(this.guarded ? { state: CLOSED } : {}) }
  }

  stampOf = (page: number): number => {
    const { stamps, every } = this.store.get()
    return every * 100_000 + (stamps.get(page) ?? 0)
  }

  async ask<T>(question: Record<string, unknown>): Promise<T | null> {
    return this.engine.call<T>('ask', question).catch(() => null)
  }

  pictureOf(page: number, scale: number): Promise<ImageBitmap | null> {
    return this.engine.call<ImageBitmap>('picture', { page, scale, region: null }).catch((cause: unknown) => (this.refuse(cause), null))
  }

  async select(from: Spot, to: Spot, unit: 'letter' | 'word' | 'line' | 'page'): Promise<void> {
    const chosen = await this.ask<Chosen>({ ask: 'select', from, to, unit })
    this.store.set({ chosen: chosen && chosen.text ? chosen : null })
  }

  clear(): void {
    if (this.store.get().chosen) this.store.set({ chosen: null })
  }

  find(words: string, options: { exact: boolean; whole: boolean; from: number }, found: (hits: Hit[], done: number) => void): Promise<unknown> {
    const pages = this.store.get().view.pages.length
    return this.engine.each<{ hits: Hit[]; done: number }>('find', ({ hits, done }) => found(hits, done), { ask: 'find', words, pages, ...options }).catch(() => null)
  }

  stopFinding(): void {
    void this.engine.call('stop').catch(() => null)
  }

  async export(as: string, more: Record<string, unknown> = {}): Promise<Bytes | null> {
    if (!(await this.ready())) return null
    return this.engine.call<Bytes>('export', JSON.stringify({ as, ...more })).catch((cause: unknown) => (this.refuse(cause), null))
  }

  async archive(): Promise<Bytes | Hindrance[] | null> {
    if (!(await this.ready())) return null
    return this.engine.call<Bytes>('export', JSON.stringify({ as: 'archive' })).catch((cause: unknown) => hindrancesOf(cause) ?? (this.refuse(cause), null))
  }

  async split(how: Record<string, unknown>): Promise<Bytes[] | null> {
    if (!(await this.ready())) return null
    return this.engine.call<Bytes[]>('split', JSON.stringify(how)).catch((cause: unknown) => (this.refuse(cause), null))
  }

  async compare(name: string, bytes: Bytes): Promise<Compared | null> {
    if (!(await this.ready())) return null
    return this.engine.call<Compared>('compare', name, bytes).catch((cause: unknown) => (this.refuse(cause), null))
  }

  attachment(place: number): Promise<Bytes | null> {
    return this.engine.call<Bytes>('attachment', place).catch((cause: unknown) => (this.refuse(cause), null))
  }

  async saved(whole: boolean): Promise<{ bytes: Bytes; stamp: number; kept: number }> {
    if (this.file.bytes.length > 0) return { bytes: this.file.bytes, stamp: 0, kept: 0 }
    const [stamp, kept, bytes] = await this.engine.call<[number, number, Bytes]>('save', whole)
    return { bytes, stamp, kept }
  }

  kept(stamp: number): void {
    void this.engine.call('kept', stamp).catch(() => null)
  }

  refuse = (cause: unknown): void => {
    this.store.set({ refused: messageOf(cause) })
  }

  newest(kind: string, page: number): Comment | null {
    return newestOf(this.store.get().view.comments, kind, page)
  }

  stop(): void {
    this.engine.stop()
  }
}
