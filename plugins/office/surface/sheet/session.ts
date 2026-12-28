import type { Words } from '../core/words.ts'
import { isTaken, refusal } from './refusals.ts'
import type { Engine } from '../../../../kit/shared/surface/engine.ts'
import { hangFonts } from '../core/fonts.ts'
import { Session, type Params, type Request } from '../core/session.ts'
import type { Chosen, Frame, Status, Style, View, Window } from './types.ts'

export type SheetState = {
  view: View
  window: Window | null
  status: Status
  disabled: ReadonlySet<string>
  refused: string | null
  chosen: Chosen | null
  extending: boolean
}

const PLAIN: Style = { font: 'Calibri', size: 11, bold: false, italic: false, underline: 'None', strike: false, vert: 'Baseline', color: null, fill: null, borders: null, h: 'General', v: 'Bottom', wrap: false, shrink: false, indent: 0, rotation: 0, format: 'General' }

const FIRST: SheetState = {
  view: { revision: 0, sheets: [], sheet: 0, active: [0, 0], ranges: [], cell: { name: 'A1', frame: [0, 0, 64, 20], text: '', shown: '', formula: false, error: false, list: false, link: null, comment: null }, edge: null, undo: null, redo: null, dirty: false, copying: false, window: null },
  window: null,
  status: {
    stats: { count: 0, numeric: 0, average: null, sum: null, least: null, most: null },
    look: PLAIN,
    merged: false,
    table: null,
    filter: false,
    frozen: false,
    view: 'normal',
    pivot: null,
    spark: null,
    protected: false,
    gridlines: true,
    headings: true,
    formulas: false,
    zeros: true,
    zoom: 100,
  },
  disabled: new Set(),
  refused: null,
  chosen: null,
  extending: false,
}

export const placeKey = ({ sheet, active, ranges }: View): string => `${sheet}:${active.join()}:${ranges.join(';')}`

const PLACED = ['range', 'cell', 'sheet', 'id', 'rows', 'cols', 'chart', 'table']
const repeatable = (id: string, params: Params) => /^(home|format)\./.test(id) && !PLACED.some((key) => key in params)

export class SheetSession extends Session<SheetState> {
  private place: Frame = [0, 0, 1600, 1000]
  private wanted: Frame | null = null
  private looking = false
  carried = ''
  spoken: string | null = null
  sought: Params | null = null
  onTaken: (id: string, params: Params) => void = () => undefined
  private taken = false
  private done: [id: string, params: Params] | null = null

  constructor(engine: Engine, requested: (request: Request) => void) {
    super(engine, requested, FIRST)
  }

  protected override async greeted(): Promise<void> {
    hangFonts(this.engine.assets)
    await this.engine.call('speak', document.documentElement.lang)
  }

  look(place: Frame): void {
    this.wanted = place
    if (!this.looking) void this.follow()
  }

  override async ask<T>(id: string, params: Params = {}): Promise<T | null> {
    const answer = await this.engine.call<{ ok?: { value: T } }>('ask', id, JSON.stringify(params)).catch(() => null)
    return answer?.ok?.value ?? null
  }

  override async exact(id: string, params: Params = {}): Promise<unknown> {
    const value = await super.exact(id, params)
    if (id === 'room.take') this.carried = placeKey(this.store.get().view)
    return value
  }

  choose(chosen: Chosen | null): void {
    this.store.set({ chosen })
  }

  extend(extending: boolean): void {
    if (this.store.get().extending !== extending) this.store.set({ extending })
  }

  async findNext(): Promise<boolean> {
    return this.sought !== null && (await this.run('edit.find', this.sought)) !== null
  }

  again(): Promise<unknown> {
    return this.done ? this.run(...this.done) : Promise.resolve()
  }

  async speaks(lang: string): Promise<void> {
    await this.ask('spell.speak', { lang })
    this.spoken = lang
  }

  override run(id: string, params: Params = {}): Promise<unknown> {
    if (repeatable(id, params) && this.commands.get(id)?.changes) this.done = [id, params]
    if (id.startsWith('pivot.') && !('replace' in params)) return this.pivoted(id, params)
    return id.startsWith('insert.') ? this.inserted(id, params) : this.send(id, params)
  }

  private async pivoted(id: string, params: Params): Promise<unknown> {
    this.taken = false
    const value = await this.send(id, params)
    if (!this.taken) return value
    this.store.set({ refused: null })
    this.onTaken(id, params)
    return undefined
  }

  private async inserted(id: string, params: Params): Promise<unknown> {
    const { view, window } = this.store.get()
    const held = new Set(window?.objects.map((thing) => `${thing.kind} ${thing.id}`))
    const value = await this.send(id, params)
    const after = this.store.get()
    const fresh = after.window?.objects.filter((thing) => !held.has(`${thing.kind} ${thing.id}`)) ?? []
    if (after.view.sheet === view.sheet && fresh[0]) this.choose({ kind: fresh[0].kind, id: fresh[0].id })
    return value
  }

  protected override show(view: View): void {
    const before = this.store.get()
    const window = view.window ?? before.window
    const still = view.sheet === before.view.sheet && String(view.active) === String(before.view.active)
    const chosen = still && before.chosen && window?.objects.some(({ kind, id }) => kind === before.chosen?.kind && id === before.chosen.id) ? before.chosen : null
    const extending = before.extending && view.sheet === before.view.sheet
    this.store.set({ window, chosen, extending })
    super.show(view)
  }

  protected override reason(text: string): Words {
    this.taken = isTaken(text)
    return refusal(text)
  }

  private async follow(): Promise<void> {
    this.looking = true
    while (this.wanted) {
      this.place = this.wanted
      this.wanted = null
      const window = await this.engine.call<Window>('window', ...this.place).catch(() => null)
      if (window) this.store.set({ window })
    }
    this.looking = false
  }
}
