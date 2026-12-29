import { icon, type IconName } from '@a-cloud/ui/surface'
import { EditorView, WidgetType } from '@codemirror/view'
import type { Words } from '../core/words.ts'
import { into, kin, startOf, type Kin } from './around.ts'
import { put } from './formulas.ts'
import { acrossOf, cellChange, columnBeside, gridOf, rowBelow, shownCell, withoutColumn, withoutRow, type Cell, type Change, type Grid } from './table.ts'

type Spot = { row: number; column: number }

const FORMULA = /^\$([^$]+)\$$/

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
    new Drawn(view, dom, this.source, grid, around).draw()
    return dom
  }

  override ignoreEvent(): boolean {
    return true
  }
}

class Drawn {
  private spot: Spot = { row: 0, column: 0 }

  constructor(
    private readonly view: EditorView,
    private readonly dom: HTMLElement,
    private readonly source: string,
    private readonly grid: Grid,
    private readonly around: Kin,
  ) {}

  draw(): void {
    const table = document.createElement('table')
    for (const [row, cells] of this.grid.rows.entries()) {
      const line = table.insertRow()
      let column = 0
      for (const cell of cells) {
        const place = line.insertCell()
        place.colSpan = cell.across
        place.style.textAlign = { c: 'center', r: 'right' }[/[lcr]/.exec(this.grid.columns[column] ?? '')?.[0] ?? ''] ?? 'start'
        this.fill(place, cell, { row, column })
        column += cell.across
      }
    }
    const scroll = document.createElement('div')
    scroll.className = 'rich-table-scroll'
    scroll.append(table)
    this.dom.append(scroll)
    if (this.around.mayWrite) this.dom.append(this.tools())
    const wanted = resumed
    if (wanted) queueMicrotask(() => this.inputs()[this.placeOf(wanted)]?.focus())
  }

  private inputs(): HTMLInputElement[] {
    return [...this.dom.querySelectorAll('input')]
  }

  private placeOf({ row, column }: Spot): number {
    const before = this.grid.rows.slice(0, row).reduce((sum, cells) => sum + cells.length, 0)
    return before + Math.min(column, (this.grid.rows[row]?.length ?? 1) - 1)
  }

  private fill(place: HTMLTableCellElement, cell: Cell, spot: Spot): void {
    const input = document.createElement('input')
    const words = shownCell(cell.source)
    input.defaultValue = words === '~' ? '' : words
    input.readOnly = !this.around.mayWrite || cell.across > 1
    input.size = Math.max(4, Math.min(40, input.value.length))
    input.ariaLabel = this.around.say([`Row ${spot.row + 1}, column ${spot.column + 1}`, `Zeile ${spot.row + 1}, Spalte ${spot.column + 1}`])
    input.addEventListener('focus', () => (this.spot = spot))
    input.addEventListener('change', () => setTimeout(() => this.keep(input, cell)))
    input.addEventListener('keydown', (event) => {
      if (event.key === 'Enter') this.move(event, input, spot, 1)
      if (event.key === 'ArrowDown') this.move(event, input, spot, 1)
      if (event.key === 'ArrowUp') this.move(event, input, spot, -1)
    })
    place.append(input)
    const formula = FORMULA.exec(acrossOf(cell.source))
    if (!formula) return
    const shown = document.createElement('span')
    if (put(shown, formula[1] ?? '', false, this.around.macros())) place.append(shown)
  }

  private keep(input: HTMLInputElement, cell: Cell): void {
    if (!input.isConnected) return
    const at = this.inputs().findIndex((one) => one === document.activeElement)
    resumed = at < 0 ? null : this.spot
    this.apply([cellChange(cell, input.value)])
    resumed = null
  }

  private pending(): Change[] {
    const at = this.inputs().findIndex((one) => one === document.activeElement)
    const input = this.inputs()[at]
    const cell = this.grid.rows.flat()[at]
    return input && cell && input.value !== input.defaultValue ? [cellChange(cell, input.value)] : []
  }

  private move(event: KeyboardEvent, input: HTMLInputElement, { row, column }: Spot, by: number): void {
    event.preventDefault()
    const next = this.inputs()[this.placeOf({ row: row + by, column })]
    if (!this.grid.rows[row + by] || !next) return input.blur()
    next.focus()
  }

  private apply(changes: readonly Change[]): void {
    const start = startOf(this.view, this.dom)
    const kept = changes.filter(({ from, to, insert }) => from !== to || insert !== '')
    if (kept.length === 0 || this.view.state.sliceDoc(start, start + this.source.length) !== this.source) return
    this.view.dispatch({ changes: kept.map(({ from, to, insert }) => ({ from: start + from, to: start + to, insert })), userEvent: 'input' })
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
    const act = (sign: IconName, words: Words, next: Spot, changes: () => Change[], isKept: boolean) =>
      add(sign, words, () => {
        const pending = isKept ? this.pending() : []
        resumed = { row: Math.max(0, this.spot.row + next.row), column: Math.max(0, this.spot.column + next.column) }
        this.apply([...pending, ...changes()])
        resumed = null
      })
    act('insert-cells', ['Row', 'Zeile'], { row: 1, column: 0 }, () => rowBelow(this.grid, this.spot.row), true)
    act('insert-cells', ['Column', 'Spalte'], { row: 0, column: 1 }, () => columnBeside(this.grid, this.spot.column), true)
    act('delete-cells', ['Remove row', 'Zeile entfernen'], { row: -1, column: 0 }, () => withoutRow(this.grid, this.spot.row), false)
    act('delete-cells', ['Remove column', 'Spalte entfernen'], { row: 0, column: -1 }, () => withoutColumn(this.source, this.grid, this.spot.column), false)
    add('edit', ['Source', 'Quelltext'], () => into(this.view, this.dom, 2))
    return bar
  }
}
