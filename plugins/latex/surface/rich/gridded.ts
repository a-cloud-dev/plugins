import { icon, type IconName } from '@a-cloud/ui/surface'
import { EditorView, WidgetType } from '@codemirror/view'
import type { Words } from '../core/words.ts'
import { into, kin, startOf, steppedBack, type Kin } from './around.ts'
import { Field } from './field.ts'
import { put } from './formulas.ts'
import { acrossOf, cellChange, columnBeside, gridOf, movedTo, placeIn, rowBelow, withoutColumn, withoutRow, type Cell, type Change, type Grid } from './table.ts'

type Spot = { row: number; column: number; caret?: number }

const FORMULA = /^\$([^$]+)\$$/

const all = new WeakMap<HTMLElement, Drawn>()

let resumed: Spot | null = null

export function intoFirst(insert: () => void): void {
  resumed = { row: 0, column: 0 }
  insert()
  resumed = null
}

export class Gridded extends WidgetType {
  constructor(private readonly source: string) {
    super()
  }

  override eq(other: Gridded): boolean {
    return other.source === this.source
  }

  override get estimatedHeight(): number {
    return 40 + 34 * this.source.split('\\\\').length
  }

  override toDOM(view: EditorView): HTMLElement {
    const dom = document.createElement('div')
    dom.className = 'rich-table'
    const grid = gridOf(this.source)
    const around = view.state.facet(kin)
    if (!grid || !around) {
      dom.className = 'rich-unread'
      dom.textContent = this.source
      dom.addEventListener('mousedown', (event) => (event.preventDefault(), into(view, dom, 2)))
      return dom
    }
    const drawn = new Drawn(view, dom, this.source, grid, around)
    drawn.draw(resumed)
    all.set(dom, drawn)
    return dom
  }

  override updateDOM(dom: HTMLElement): boolean {
    const grid = gridOf(this.source)
    const drawn = all.get(dom)
    if (!grid || !drawn) return false
    drawn.renew(this.source, grid, resumed)
    return true
  }

  override ignoreEvent(): boolean {
    return true
  }
}

const textsOf = (row: readonly Cell[] | undefined): string[] => (row ?? []).map(({ source }) => source)
const linesOf = ({ rows }: Grid): string[] => rows.map((row) => textsOf(row).join('&'))
const shapeOf = ({ rows, columns }: Grid): string => JSON.stringify([columns, rows.map((row) => row.map(({ across }) => across))])

class Drawn {
  private spot: Spot
  private cells: { field: Field; place: HTMLElement }[][] = []

  constructor(
    private readonly view: EditorView,
    private readonly dom: HTMLElement,
    private source: string,
    private grid: Grid,
    private readonly around: Kin,
  ) {
    this.spot = { row: grid.rows.length - 1, column: Math.max(1, grid.columns.length) - 1 }
  }

  draw(wanted: Spot | null): void {
    const table = document.createElement('table')
    this.cells = this.grid.rows.map((cells, row) => {
      const line = table.insertRow()
      let column = 0
      return cells.map((cell) => {
        const place = line.insertCell()
        place.colSpan = cell.across
        place.style.textAlign = { c: 'center', r: 'right' }[/[lcr]/.exec(this.grid.columns[column] ?? '')?.[0] ?? ''] ?? 'start'
        const field = this.fieldAt({ row, column }, cell.across > 1)
        place.append(field.input)
        column += cell.across
        return { field, place }
      })
    })
    this.fill()
    const scroll = document.createElement('div')
    scroll.className = 'rich-table-scroll'
    scroll.append(table)
    this.dom.replaceChildren(scroll, ...(this.around.mayWrite ? [this.tools()] : []))
    if (wanted) queueMicrotask(() => this.enter(wanted))
  }

  renew(source: string, grid: Grid, wanted: Spot | null): void {
    const before = this.grid
    this.source = source
    this.grid = grid
    if (shapeOf(before) === shapeOf(grid)) {
      this.fill()
      if (wanted) this.enter(wanted)
      return
    }
    const input = this.dom.contains(document.activeElement) ? this.fieldOf(this.spot)?.input : undefined
    const row = movedTo(linesOf(before), linesOf(grid), this.spot.row)
    const column = movedTo(textsOf(before.rows[this.spot.row]), textsOf(grid.rows[row]), this.spot.column)
    this.draw(wanted ?? (input ? { row, column, caret: input.selectionStart ?? 0 } : null))
  }

  private fill(): void {
    for (const [row, cells] of this.grid.rows.entries())
      for (const [at, cell] of cells.entries()) {
        const drawn = this.cells[row]?.[at]
        if (drawn) this.show(drawn.field, drawn.place, cell)
      }
  }

  private show(field: Field, place: HTMLElement, cell: Cell): void {
    field.show(cell.source)
    field.input.size = Math.max(4, Math.min(40, field.input.value.length))
    place.querySelector('span')?.remove()
    const formula = FORMULA.exec(acrossOf(cell.source))
    if (!formula) return
    const shown = document.createElement('span')
    if (put(shown, formula[1] ?? '', false, this.around.macros())) place.append(shown)
  }

  private fieldOf({ row, column }: Spot): Field | undefined {
    const cells = this.grid.rows[row]
    return cells && this.cells[row]?.[placeIn(cells, column)]?.field
  }

  private enter(spot: Spot): void {
    const input = this.fieldOf(spot)?.input
    if (document.activeElement !== input) input?.focus()
    if (input && spot.caret !== undefined) input.setSelectionRange(spot.caret, spot.caret)
  }

  private fieldAt(spot: Spot, isWide: boolean): Field {
    const field = new Field((insert) => this.write(field, spot, insert))
    const { input } = field
    input.readOnly = !this.around.mayWrite || isWide
    input.ariaLabel = this.around.say([`Row ${spot.row + 1}, column ${spot.column + 1}`, `Zeile ${spot.row + 1}, Spalte ${spot.column + 1}`])
    input.addEventListener('focus', () => (this.spot = spot))
    input.addEventListener('keydown', (event) => {
      if (event.isComposing) return
      steppedBack(this.view, event)
      if (event.key === 'Enter' || event.key === 'ArrowDown') this.move(event, spot, 1)
      if (event.key === 'ArrowUp') this.move(event, spot, -1)
    })
    return field
  }

  private write({ input }: Field, spot: Spot, insert: string): void {
    const cells = this.grid.rows[spot.row]
    const cell = cells?.[placeIn(cells, spot.column)]
    if (!cell) return
    const isHere = document.activeElement === input
    this.apply([cellChange(cell, insert)], isHere ? { ...spot, caret: input.selectionStart ?? 0 } : resumed)
  }

  private move(event: KeyboardEvent, { row, column }: Spot, by: number): void {
    event.preventDefault()
    this.fieldOf({ row, column })?.settle()
    this.fieldOf({ row: row + by, column })?.input.focus()
  }

  private apply(changes: readonly Change[], next: Spot | null): void {
    const start = startOf(this.view, this.dom)
    const kept = changes.filter(({ from, to, insert }) => from !== to || insert !== '')
    if (kept.length === 0 || this.view.state.sliceDoc(start, start + this.source.length) !== this.source) return
    resumed = next
    this.view.dispatch({ changes: kept.map(({ from, to, insert }) => ({ from: start + from, to: start + to, insert })) })
    resumed = null
  }

  private tools(): HTMLElement {
    const bar = document.createElement('div')
    bar.className = 'rich-table-tools'
    const add = (sign: IconName, words: Words, act: () => void) => {
      const button = document.createElement('button')
      button.type = 'button'
      button.className = 'ac-button ac-quiet'
      button.append(icon(sign, { size: 16 }), this.around.say(words))
      button.addEventListener('mousedown', (event) => event.preventDefault())
      button.addEventListener('click', act)
      bar.append(button)
    }
    const act = (sign: IconName, words: Words, next: Spot, changes: () => Change[]) =>
      add(sign, words, () => {
        this.fieldOf(this.spot)?.settle()
        this.apply(changes(), { row: Math.max(0, this.spot.row + next.row), column: Math.max(0, this.spot.column + next.column) })
      })
    act('insert-cells', ['Row', 'Zeile'], { row: 1, column: 0 }, () => rowBelow(this.grid, this.spot.row))
    act('insert-cells', ['Column', 'Spalte'], { row: 0, column: 1 }, () => columnBeside(this.grid, this.spot.column))
    act('delete-cells', ['Remove row', 'Zeile entfernen'], { row: -1, column: 0 }, () => withoutRow(this.grid, this.spot.row))
    act('delete-cells', ['Remove column', 'Spalte entfernen'], { row: 0, column: -1 }, () => withoutColumn(this.source, this.grid, this.spot.column))
    add('edit', ['Source', 'Quelltext'], () => into(this.view, this.dom, 2))
    return bar
  }
}
