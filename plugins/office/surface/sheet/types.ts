import type { Params } from '../core/session.ts'

export type Area = readonly [top: number, left: number, bottom: number, right: number]
export type Frame = readonly [x: number, y: number, width: number, height: number]
export type Line = readonly [index: number, start: number, size: number]
export type Edge = readonly [kind: 'solid' | 'dashed' | 'dotted' | 'dashdot' | 'double', width: number, colour: string]

export type Style = {
  font: string
  size: number
  bold: boolean
  italic: boolean
  underline: string
  strike: boolean
  vert: string
  color: string | null
  fill: string | null
  borders: readonly (Edge | null)[] | null
  h: string
  v: string
  wrap: boolean
  shrink: boolean
  indent: number
  rotation: number
  format: string
}

export type Extra = {
  bar?: readonly [part: number, colour: string, gradient: boolean]
  icon?: readonly [set: string, at: number]
  repeat?: readonly [filler: string, at: number]
  spark?: readonly Prim[]
}

export type Cell = readonly [row: number, col: number, text: string, style: number, flags: number, extra: Extra | null]

export const FLAG = { numeric: 1, comment: 2, filter: 4, filtered: 8, link: 16, box: 32, ticked: 64, fitted: 128, error: 256 } as const

type Rgba = readonly [number, number, number, number]
type Stroke = readonly [colour: Rgba, width: number] | null

export type Prim =
  | { Rect: { x: number; y: number; w: number; h: number; fill: Rgba | null; stroke: Stroke; radius: number } }
  | { Line: { pts: readonly (readonly [number, number])[]; color: Rgba; width: number; dash: boolean } }
  | { Polygon: { pts: readonly (readonly [number, number])[]; fill: Rgba; stroke: Stroke } }
  | { Wedge: { cx: number; cy: number; r_outer: number; r_inner: number; a0: number; a1: number; fill: Rgba; stroke: Stroke } }
  | { Circle: { cx: number; cy: number; r: number; fill: Rgba | null; stroke: Stroke } }
  | { Text: { x: number; y: number; text: string; size: number; color: Rgba; bold: boolean; align: string; valign: string; rotation: number } }

export type ObjectKind = 'chart' | 'image' | 'shape'

type Point = readonly [number, number]
type Ink = { colour: readonly number[] | null }

export type EquationItem = Ink &
  (
    | { kind: 'glyph'; at: Point; size: number; text: string; box: readonly [width: number, height: number, depth: number]; family: 'serif' | 'sans' | 'mono' | 'large'; bold: boolean; italic: boolean }
    | { kind: 'rule'; at: Point; size: Point }
    | { kind: 'path'; at: Point; outline: string; filled: boolean }
  )

export type Equation = { size: Point; items: readonly EquationItem[] }

export type Thing = {
  kind: ObjectKind
  id: number
  frame: Frame
  moves: string
  title: string | null
  alt: { text: string; decorative: boolean }
  chart?: { kind: string; legend: string; labels: boolean; gridlines: boolean; table: boolean; x: string | null; y: string | null; source: string | null }
  shape?: string
  turn?: number
  math?: Equation | null
  fill?: string | null
  line?: string | null
  width?: number
  text?: { size: number; bold: boolean; italic: boolean; font: string | null; color: string | null; align: string | null; anchor: string | null }
}

export type Group = readonly [level: number, start: number, end: number, summary: number, folded: boolean]
export type Side = { levels: number; groups: readonly Group[] }

export type Part = {
  sheet: number
  rows: readonly Line[]
  cols: readonly Line[]
  cells: readonly Cell[]
  styles: readonly Style[]
  merges: readonly (readonly [top: number, left: number, bottom: number, right: number, x: number, y: number, width: number, height: number])[]
  objects: readonly Thing[]
  end: readonly [height: number, width: number]
  gridlines: boolean
  headings: boolean
}

export type Margins = readonly [left: number, right: number, top: number, bottom: number, header: number, footer: number]
export type EdgeText = { text: string; bold: boolean; italic: boolean; size: number | null }
export type Leaf = { frame: Frame; body: Frame; number: number | null; header: readonly EdgeText[]; footer: readonly EdgeText[] }
export type Paper = { leaves: readonly Leaf[]; dot: number; width: number; margins: Margins; end: readonly [height: number, width: number] }

export type Page = readonly [x: number, y: number, width: number, height: number, above: number, beside: number]

export type Window = Part & {
  place: Frame
  frozen: readonly [height: number, width: number]
  pages: readonly Page[]
  paper: Paper | null
  outline: { rows: Side; cols: Side } | null
}

type SheetTab = { name: string; color: string | null; hidden: boolean }

type ActiveCell = {
  name: string
  frame: Frame
  text: string
  shown: string
  formula: boolean
  error: boolean
  list: boolean
  link: string | null
  comment: { author: string; text: string; threaded: boolean } | null
}

export type View = {
  revision: number
  sheets: readonly SheetTab[]
  sheet: number
  active: readonly [row: number, col: number]
  ranges: readonly Area[]
  cell: ActiveCell
  edge: Frame | null
  undo: string | null
  redo: string | null
  dirty: boolean
  copying: boolean
  window: Window | null
}

export type Table = {
  name: string
  style: string
  headerRow: boolean
  totalRow: boolean
  bandedRows: boolean
  bandedColumns: boolean
  firstColumn: boolean
  lastColumn: boolean
  filter: boolean
  range: Area
}

export type Spark = {
  type: 'line' | 'column' | 'winLoss'
  color: string | null
  markers: boolean
  high: boolean
  low: boolean
  first: boolean
  last: boolean
  negative: boolean
  range: string | null
  location: string | null
}

export type Pivot = { name: string; style: string; subtotals: string; grandTotals: string; layout: string }

export type Status = {
  stats: { count: number; numeric: number; average: string | null; sum: string | null; least: string | null; most: string | null }
  look: Style
  merged: boolean
  table: Table | null
  filter: boolean
  frozen: boolean
  view: 'normal' | 'pageLayout' | 'pageBreakPreview'
  pivot: Pivot | null
  spark: Spark | null
  protected: boolean
  gridlines: boolean
  headings: boolean
  formulas: boolean
  zeros: boolean
  zoom: number
}

export type Chosen = { kind: ObjectKind; id: number }

export type PageSetup = {
  orientation: string
  paper: string
  margins: readonly number[]
  scale: number
  fit_to: readonly [number, number] | null
  gridlines: boolean
  headings: boolean
  center_h: boolean
  center_v: boolean
  header: string
  footer: string
  print_area: unknown
  title_rows: readonly [number, number] | null
  title_cols: readonly [number, number] | null
} & Params
