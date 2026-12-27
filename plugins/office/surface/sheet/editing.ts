import { Store } from '../core/store.ts'
import { canPoint, closed, turnAbsolute } from './formula.ts'
import { areaName, sheetPrefix } from './names.ts'
import type { SheetSession } from './session.ts'
import type { Area, Frame, View } from './types.ts'

export type Then = 'down' | 'up' | 'right' | 'left' | 'stay' | 'all' | 'array'
export type Place = 'cell' | 'bar'

export type Written = {
  text: string
  caret: readonly [start: number, end: number]
  moved: number
  mode: 'enter' | 'edit'
  place: Place
  sheet: number
  cell: readonly [row: number, col: number]
  frame: Frame
  held: string | null
  point: { from: number; end: number; area: Area; anchor: readonly [number, number] } | null
}

type Question = { title: string | null; message: string; hard: boolean; then: Then }

type Held = { now: Written | null; left: Written | null; question: Question | null; error: string | null }
type Checked = { ok: boolean; message?: string; title?: string; style?: string }

export class Editing {
  readonly store = new Store<Held>({ now: null, left: null, question: null, error: null })

  private sheet = ''
  private waiting: Promise<unknown> | null = null

  constructor(
    private session: SheetSession,
    private german: boolean,
    private readOnly: boolean,
  ) {
    session.onView((view) => this.moved(view))
    session.finish = () => this.commit('stay')
    session.busy = () => this.now !== null
    this.store.subscribe(() => session.onHalf(this.isHalf))
  }

  get now(): Written | null {
    return this.store.get().now
  }

  private get isHalf(): boolean {
    const { now, left } = this.store.get()
    return left !== null || (now !== null && now.text !== (now.held ?? ''))
  }

  hold(work: Promise<unknown>): void {
    const held = Promise.allSettled([this.waiting, work])
    this.waiting = held
    void held.then(() => {
      if (this.waiting === held) this.waiting = null
    })
  }

  ready(act: () => void): void {
    if (this.waiting) void this.waiting.then(act)
    else act()
  }

  begin(text: string | null, mode: Written['mode'], place: Place = 'cell'): void {
    if (this.readOnly || this.now) return
    this.session.extend(false)
    const { view } = this.session.store.get()
    const held = text ?? view.cell.text
    this.sheet = view.sheets[view.sheet]?.name ?? ''
    this.store.set({ now: { text: held, caret: [held.length, held.length], moved: 0, mode, place, sheet: view.sheet, cell: view.active, frame: view.cell.frame, held: text === null ? held : null, point: null }, question: null, error: null })
  }

  change(text: string, caret: number, end = caret): void {
    if (this.now) this.set({ text, caret: [caret, end], point: null })
  }

  caret(start: number, end: number): void {
    const { now } = this
    if (!now || (now.caret[0] === start && now.caret[1] === end)) return
    this.set({ caret: [start, end], point: null })
  }

  settle(): void {
    if (this.now?.mode === 'enter') this.set({ mode: 'edit', point: null })
    else if (this.now) this.set({ mode: 'enter' })
  }

  place(place: Place): void {
    if (this.now && this.now.place !== place) this.set({ place, mode: 'edit' })
  }

  put(text: string, from: number, end: number): void {
    const { now } = this
    if (!now) return
    this.move({ text: now.text.slice(0, from) + text + now.text.slice(end), caret: from + text.length })
  }

  get pointing(): boolean {
    const { now } = this
    return now !== null && (now.point !== null || (now.caret[0] === now.caret[1] && canPoint(now.text, now.caret[0], this.german)))
  }

  point(area: Area, anchor: readonly [number, number]): void {
    const { now } = this
    if (!now || !this.pointing) return
    const { view } = this.session.store.get()
    const prefix = view.sheet === now.sheet ? '' : sheetPrefix(view.sheets[view.sheet]?.name ?? '')
    const from = now.point?.from ?? now.caret[0]
    const end = now.point?.end ?? now.caret[0]
    const name = prefix + areaName(area)
    const text = now.text.slice(0, from) + name + now.text.slice(end)
    const caret = from + name.length
    this.set({ text, caret: [caret, caret], moved: now.moved + 1, point: { from, end: caret, area, anchor } })
  }

  turn(): void {
    const { now } = this
    const turned = now && turnAbsolute(now.text, now.caret[0])
    if (turned) this.move(turned)
  }

  async commit(then: Then, sure = false): Promise<boolean> {
    const { now } = this
    if (!now) return true
    this.store.set({ now: null, left: now, question: null, error: null })
    if (this.waiting) await this.waiting
    if (this.session.store.get().view.sheet !== now.sheet) void this.session.run('sheet.activate', { sheet: now.sheet })
    const { refused, value } = await this.session.attempt<Checked | null>('surface.enter', { text: closed(now.text), then, check: !sure })
    const failed = value && !value.ok
    if (this.store.get().left === now) this.store.set({ left: null })
    if (!refused && !failed) return true
    this.store.set({ now, error: refused, question: failed ? { title: value.title || null, message: value.message ?? '', hard: value.style === 'Stop', then } : null })
    return false
  }

  async cancel(): Promise<void> {
    const { now } = this
    this.store.set({ now: null, question: null, error: null })
    if (now && this.session.store.get().view.sheet !== now.sheet) await this.session.run('sheet.activate', { sheet: now.sheet })
  }

  answer(): void {
    this.store.set({ question: null })
  }

  private moved({ sheet, sheets, active, cell }: View): void {
    const known = sheets.findIndex(({ name }) => name === this.sheet)
    if (this.now && known >= 0 && known !== this.now.sheet) this.set({ sheet: known })
    const { now } = this
    if (!now || now.sheet !== sheet || (now.cell[0] === active[0] && now.cell[1] === active[1])) return
    if (now.held === null || !now.text.startsWith(now.held)) return this.set({ cell: active, frame: cell.frame, held: null })
    const text = cell.text + now.text.slice(now.held.length)
    this.set({ cell: active, frame: cell.frame, held: cell.text, text, caret: [text.length, text.length], moved: now.moved + 1 })
  }

  private move({ text, caret }: { text: string; caret: number }): void {
    const { now } = this
    if (now) this.set({ text, caret: [caret, caret], moved: now.moved + 1, point: null })
  }

  private set(part: Partial<Written>): void {
    const { now } = this
    if (now) this.store.set({ now: { ...now, ...part }, error: null })
  }
}
