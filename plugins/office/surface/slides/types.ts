export type Point = readonly [x: number, y: number]
export type Quad = readonly Point[]
export type Place = { x: number; y: number; w: number; h: number; rot: number; flipH: boolean; flipV: boolean }

export type Item = {
  id: number
  name: string
  kind: 'placeholder' | 'textBox' | 'shape' | 'picture' | 'group' | 'connector' | 'table' | 'chart' | 'video' | 'audio'
  place: Place
  corners: Quad
  rotate: Point | null
  adjust: Quad
  line: boolean
  locked: boolean
  points: { vertices: readonly Quad[]; chosen: { at: Point; in: Point | null; out: Point | null; path: number; index: number } | null } | null
}

export type SlideFacts = { id: number; stamp: number; hidden: boolean; section: number | null; moves: boolean; after: number | null; animated: boolean; comments: number }

export type Target = { kind: 'slides' | 'handout' | 'notesMaster' } | { kind: 'master'; master: number } | { kind: 'layout'; master: number; layout: number }

type Tool = { kind: 'select' | 'textBox' } | { kind: 'shape'; preset: string } | { kind: 'ink'; mode: string; color: { r: number; g: number; b: number; a: number }; width: number }

export type View = {
  revision: number
  edits: number
  size: readonly [width: number, height: number]
  target: Target
  slide: number
  picked: readonly number[]
  slides: readonly SlideFacts[]
  shapes: readonly Item[]
  text: { shape: number; caret: readonly [Point, Point] | null; empty: boolean; marked: readonly Quad[]; cell: readonly [number, number] | null; notes: boolean; composing: boolean } | null
  cells: readonly Quad[]
  comments: readonly (readonly [x: number, y: number, resolved: boolean])[]
  guides: readonly (readonly [vertical: boolean, at: number])[]
  drawing: {
    tool: Tool
    sticky: boolean
    dragging: boolean
    marquee: readonly [left: number, top: number, right: number, bottom: number] | null
    preview: Place | null
    guides: readonly { vertical: boolean; pos: number; from: number; to: number }[]
    ink: Quad
    path: Quad
    sites: Quad
    glue: Point | null
    painter: boolean
    animationPainter: boolean
  }
  first: number
  undo: string | null
  redo: string | null
  dirty: boolean
}

export type Look = {
  font: string
  size: number | null
  bold: boolean
  italic: boolean
  underline: boolean
  strike: boolean
  superscript: boolean
  subscript: boolean
  align: string | null
  bullets: boolean
  numbering: boolean
  painter: boolean
}

export type Transition = { kind: string; option: string; duration: number; onClick: boolean; after: number | null; sound: boolean }

export type Body = { anchor: string | null; vert: string | null; wrap: boolean | null; columns: number | null; colSpacing: number | null; insetL: number | null; insetT: number | null; insetR: number | null; insetB: number | null; autofit: { kind: string } | null }

export type ShapeKind = {
  type: string
  kind?: string
  title?: string | null
  legend?: string | null
  dataLabels?: boolean
  gridlines?: boolean
  palette?: string
  categories?: readonly string[]
  series?: readonly { name: string; values: readonly (number | null)[] }[]
  firstRow?: boolean
  lastRow?: boolean
  bandRow?: boolean
  firstCol?: boolean
  lastCol?: boolean
  bandCol?: boolean
  cols?: readonly number[]
  rows?: number
}

export type Chosen = {
  is: Item['kind']
  place: Place
  data: {
    id: number
    name: string
    descr: string
    decorative: boolean
    locked: boolean
    diagram?: object | null
    geom: { kind: string; name?: string }
    kind: ShapeKind
    fill: { kind: string } | null
    line: { width?: number | null; dash?: string | null; fill?: { kind: string } | null } | null
    text: { body: Body } | null
  }
}

export type Diagram = { id: number; place: Place; kind: string; style?: string; colors?: string; nodes: readonly { text: string; level: number }[]; point: number | null }

export type Status = {
  format: Look
  ruler: { x: number; y: number; width: number; rotated: boolean; marginLeft: number; indent: number; tabs: readonly { pos: number; align: string }[] } | null
  colours: readonly string[]
  layout: string | null
  transition: Transition | null
  hidden: boolean
  background: boolean
  graphics: boolean
  notes: string
  show: { loopUntilEsc: boolean; showType: string; useTimings: boolean; withoutAnimation: boolean; range: readonly [number, number] | null; customShow: string | null }
  footer: { date: boolean; dateText: string; footer: boolean; footerText: string; slideNumber: boolean; hideOnTitle: boolean }
  shape: Chosen | null
  diagram: Diagram | null
  count: number
}

export type Hit = { hit: { kind: string; id: number; handle?: number; text?: boolean }; turned: number } | null

export type Outline = {
  titles: readonly string[]
  sections: readonly { name: string; slides: number }[]
  masters: readonly { name: string; layouts: readonly string[] }[]
  shows: readonly string[]
  master: boolean
}

export const isFrame = ({ is, data }: Chosen): boolean => ['chart', 'table', 'object'].includes(is) || !!data.diagram
