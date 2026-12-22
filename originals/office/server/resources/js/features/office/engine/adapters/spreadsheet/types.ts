export type GridCell = {
  r: number
  c: number
  t: string
  a: 'left' | 'center' | 'right'
  b?: boolean
  i?: boolean
  u?: boolean
  w?: boolean
  fg?: string
  bg?: string
  f?: boolean
}

export type SheetTab = { name: string; visible: boolean; tabColor: string | null }

export type CellBox = { page: number; x: number; y: number; w: number; h: number }

export type GridView = {
  revision: number
  sheet: number
  sheets: SheetTab[]
  active: string
  ranges: string[]
  selection: CellBox[]
  formula: string
  freeze: { rows: number; cols: number } | null
  used: { rows: number; cols: number } | null
  defaults: { colWidth: number; rowHeight: number }
  rowIndex: number[]
  colIndex: number[]
  colWidths: number[]
  rowHeights: number[]
  merges: string[]
  window: { row: number; col: number; rows: number; cols: number }
  gridlines: boolean
  cells: GridCell[]
  stats: { count: number; numeric: number; sum: number; average: number | null }
  sheetName: string
  names: { name: string; refers: string }[]
}

export type Scroll = { row: number; col: number }

export type Span = { start: number; size: number }

export type Rect = { left: number; top: number; width: number; height: number }

export type Axis = { index: readonly number[]; sizes: readonly number[] }

export function isGridView(value: unknown): value is GridView {
  return typeof value === 'object' && value !== null && 'cells' in value && Array.isArray(value.cells) && 'active' in value && typeof value.active === 'string' && 'colWidths' in value
}
