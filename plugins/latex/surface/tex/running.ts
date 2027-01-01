import { setDiagnostics } from '@codemirror/lint'
import type { Place } from '../core/drafts.ts'
import { Store } from '../core/store.ts'
import { whole } from '../core/whole.ts'
import type { Workspace } from '../core/workspace.ts'
import { troublesIn, troublesOf, type Trouble } from './log.ts'
import { seenIn, toldBy } from './marking.ts'
import { isQuiet } from './plain.ts'
import { lineNow } from './places.ts'
import { oldLetters } from './letters.ts'
import { areSame } from './same.ts'
import { Typesetter, wasShort, wasStopped, type Loading, type Order, type Outcome, type Source, type Spot, type Told } from './typesetter.ts'

export type Running = {
  isBusy: boolean
  step: string
  load: Loading | null
  pdf: Uint8Array<ArrayBuffer> | null
  isOld: boolean
  log: string
  troubles: readonly Trouble[]
  fault: 'unloaded' | 'broken' | 'short' | 'long' | null
  took: number
  isAuto: boolean
  isDraft: boolean
  isHalting: boolean
  isChecking: boolean
  spots: readonly Spot[]
  turn: number
}

const START: Running = { isBusy: false, step: '', load: null, pdf: null, isOld: false, log: '', troubles: [], fault: null, took: 0, isAuto: true, isDraft: false, isHalting: false, isChecking: true, spots: [], turn: 0 }
const PAUSE_MS = 1200
const CHECK_MS = 600
const LONGEST_MS = 900_000
const LONGEST_ALONE_MS = 120_000
const ORDER = { error: 0, warning: 1, hint: 2 }

export class Runner {
  readonly state = new Store<Running>(START)
  private readonly work: Workspace
  private readonly typesetter: Typesetter
  private timer: ReturnType<typeof setTimeout> | null = null
  private checking: ReturnType<typeof setTimeout> | undefined
  private isWanted = false
  private isStopping = false
  private isLate = false
  private end: ReturnType<typeof setTimeout> | null = null
  private last: readonly Source[] = []
  private lastOrder = ''

  constructor(work: Workspace) {
    this.work = work
    this.typesetter = new Typesetter(work.surface, String(work.seen.get().id))
    this.typesetter.prepare()
    work.onEdited(() => (this.soon(), this.check()))
  }

  private check(): void {
    clearTimeout(this.checking)
    if (this.state.get().isChecking) this.checking = setTimeout(() => this.mark(), CHECK_MS)
  }

  turn(what: 'isAuto' | 'isDraft' | 'isHalting' | 'isChecking'): void {
    this.state.change({ [what]: !this.state.get()[what] })
    if (what === 'isDraft' || what === 'isHalting') void this.run()
    if (what === 'isChecking') this.mark()
  }

  soon(): void {
    if (!this.state.get().isAuto) return
    if (this.timer) clearTimeout(this.timer)
    this.timer = setTimeout(() => this.again(), PAUSE_MS)
  }

  private again(): void {
    if (JSON.stringify(this.order()) !== this.lastOrder || !areSame(this.last, this.work.sources())) void this.run(false, false)
  }

  private order(): Order {
    const { main, program } = this.work.seen.get()
    return { main, format: program === 'xetex' ? 'xelatex' : 'pdflatex', isDraft: this.state.get().isDraft, stopsAtFirst: this.state.get().isHalting }
  }

  private endAfter(ms: number): void {
    if (this.end) clearTimeout(this.end)
    this.end = setTimeout(() => {
      this.isLate = true
      this.typesetter.stop()
    }, ms)
  }

  async run(isFresh = false, isAsked = true): Promise<void> {
    if (this.timer) clearTimeout(this.timer)
    this.timer = null
    if (this.state.get().isBusy) {
      this.isWanted = true
      if (isAsked) this.endAfter(LONGEST_MS)
      return
    }
    const { main, isReady } = this.work.seen.get()
    if (!isReady || main === '') return
    this.isWanted = false
    this.state.change({ isBusy: true, step: this.work.room.leftOver.length > 0 ? 'arriving' : '', load: null, fault: null })
    const order = this.order()
    this.lastOrder = JSON.stringify(order)
    if (!(await whole(this.work))) this.isWanted = true
    this.state.change({ step: '' })
    const sources = this.work.sources()
    this.last = sources
    const start = performance.now()
    this.endAfter(isAsked ? LONGEST_MS : LONGEST_ALONE_MS)
    try {
      this.finished(await this.typesetter.typeset(sources, { ...order, isFirst: this.state.get().pdf === null }, isFresh, (told) => this.told(told)), performance.now() - start)
    } catch (cause) {
      const fault = this.isLate ? 'long' : this.isStopping ? null : wasShort(cause) ? 'short' : this.state.get().step === '' && !wasStopped(cause) ? 'unloaded' : 'broken'
      if (fault === 'short') this.typesetter.stop()
      this.state.change({ isBusy: false, fault, isOld: this.state.get().pdf !== null, ...(fault === 'long' ? { isAuto: false } : {}) })
    } finally {
      if (this.end) clearTimeout(this.end)
      this.isStopping = false
      this.isLate = false
    }
    if (this.isWanted) this.again()
  }

  private told(told: Told): void {
    if ('load' in told) return this.state.change({ load: told.load.loaded < told.load.total ? told.load : null })
    this.state.change('pdf' in told ? { ...told, isOld: false } : told)
  }

  stop(): void {
    this.isWanted = false
    this.isStopping = true
    this.typesetter.stop()
  }

  private finished({ pdf, log, helpers }: Outcome, took: number): void {
    const known = new Set(this.work.seen.get().entries.map(({ path }) => path))
    const old = this.work.seen.get().program === 'xetex' ? oldLetters(this.last, log) : []
    const found = [...old, ...troublesIn(log), ...helpers.flatMap(({ helper, said }) => troublesOf(helper, said))].filter((one) => !isQuiet(one))
    const troubles = found
      .map((one) => ({ ...one, path: known.has(one.path) ? one.path : '', line: this.lineOf(one) }))
      .sort((one, other) => ORDER[one.level] - ORDER[other.level])
    const said = helpers.map(({ helper, said }) => `\n\n${helper}\n${said}`).join('')
    const before = this.state.get()
    this.state.change({ isBusy: false, log: log + said, troubles, took, isOld: !pdf, pdf: pdf ?? before.pdf, spots: [], turn: before.turn + 1 })
    this.mark()
  }

  private lineOf({ path, line }: Trouble): number {
    const rows = (sources: readonly Source[]): string[] => sources.flatMap((one) => (one.path === path && 'text' in one ? one.text.toJSON() : []))
    return line > 0 ? lineNow(rows(this.last), rows(this.work.sources()), line) : line
  }

  mark(): void {
    const view = this.work.editor
    const path = this.work.entry(this.work.seen.get().active)?.path
    if (!view || !path) return
    const told = toldBy(view.state, path, this.state.get().troubles, this.work.surface.theme.locale)
    const seen = this.state.get().isChecking ? seenIn(this.work, view.state, path, told) : []
    view.dispatch(setDiagnostics(view.state, [...told, ...seen].toSorted((one, other) => one.from - other.from)))
  }

  async show(place: Place | null = this.work.place()): Promise<void> {
    if (!place || this.state.get().isBusy) return
    const spots = await this.typesetter.spots(place.path, place.line).catch(() => [])
    this.state.change({ spots })
  }

  async lists(): Promise<[string, Uint8Array][] | null> {
    const { isBusy, pdf, isOld, troubles } = this.state.get()
    if (isBusy || !pdf || isOld || troubles.some(({ level }) => level === 'error') || !areSame(this.last, this.work.sources())) return null
    return this.typesetter.lists()
  }

  async made(): Promise<[string, Uint8Array][]> {
    const { isBusy, log } = this.state.get()
    if (isBusy || !log) return []
    const files = (await this.typesetter.made().catch(() => null)) ?? []
    return [...files.filter(([path]) => !/\.(log|pdf|xdv)$/.test(path)), [this.work.seen.get().main.replace(/\.\w+$/, '') + '.log', new TextEncoder().encode(log)]]
  }

  place(page: number, x: number, y: number): Promise<Place | null> {
    return this.typesetter.line(page, x, y).catch(() => null)
  }

  async line(page: number, x: number, y: number): Promise<boolean> {
    const found = await this.place(page, x, y)
    if (found) this.work.go(found.path, found.line)
    return found !== null
  }
}
