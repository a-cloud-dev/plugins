import { CLEAR, INK, PLAIN, type Thing } from '../model/thing.ts'

export type Tool = 'select' | 'hand' | 'note' | 'text' | 'shape' | 'line' | 'pen' | 'marker' | 'eraser' | 'frame' | 'comment'
export type Look = Partial<Pick<Thing, 'stroke' | 'fill' | 'width' | 'dash' | 'opacity' | 'ink' | 'size' | 'form' | 'route' | 'head' | 'tail' | 'align'>>

type Shade = { readonly id: string; readonly words: readonly [string, string]; readonly note: string; readonly fill: string; readonly ink: string }

export const SHADES: readonly Shade[] = [
  { id: 'gray', words: ['Grey', 'Grau'], note: '#e2e4e9', fill: '#d5d8df', ink: '#6b7280' },
  { id: 'amber', words: ['Yellow', 'Gelb'], note: '#ffe48a', fill: '#ffd84d', ink: '#b7791f' },
  { id: 'orange', words: ['Orange', 'Orange'], note: '#ffcfa3', fill: '#ffb066', ink: '#d9620f' },
  { id: 'red', words: ['Red', 'Rot'], note: '#ffc4c0', fill: '#ff9d96', ink: '#d13438' },
  { id: 'pink', words: ['Pink', 'Rosa'], note: '#fcc8e1', fill: '#f79cc8', ink: '#c2317a' },
  { id: 'violet', words: ['Violet', 'Violett'], note: '#ddccfb', fill: '#bfa1f5', ink: '#7c3fd1' },
  { id: 'indigo', words: ['Indigo', 'Indigo'], note: '#cdd3fb', fill: '#a3adf6', ink: '#4b57c9' },
  { id: 'blue', words: ['Blue', 'Blau'], note: '#bfe0fd', fill: '#8cc6fb', ink: '#1a73c7' },
  { id: 'teal', words: ['Teal', 'Türkis'], note: '#b5e9e2', fill: '#7dd8cc', ink: '#0f8a7e' },
  { id: 'green', words: ['Green', 'Grün'], note: '#c4ecc3', fill: '#92d991', ink: '#2f8a3b' },
]

const shade = (id: string): Shade => SHADES.find((one) => one.id === id) ?? { id, words: [id, id], note: INK, fill: INK, ink: INK }

export const WIDTHS = [2, 4, 8] as const
export const PENS = [3, 6, 12] as const
export const MARKERS = [14, 24, 40] as const
export const SIZES = [14, 20, 28, 40, 64] as const
export const NOTE = 160
export const BOX = { w: 160, h: 100 }

export const START: Readonly<Record<Tool, Look>> = {
  select: {},
  hand: {},
  eraser: {},
  comment: {},
  note: { fill: shade('amber').note, stroke: CLEAR, size: 0 },
  text: { ink: INK, size: 28, align: 'left' },
  shape: { form: 'rect', stroke: INK, fill: CLEAR, width: 2, dash: 'solid' },
  line: { stroke: INK, width: 2, dash: 'solid', route: 'straight', head: 'arrow', tail: 'none' },
  pen: { stroke: INK, width: 3 },
  marker: { stroke: shade('amber').fill, width: 24 },
  frame: { stroke: '#b4b9c4', fill: CLEAR },
}

export function made(tool: Tool, look: Look, part: Partial<Thing>): Thing {
  const kind = tool === 'marker' ? 'pen' : tool === 'select' || tool === 'hand' || tool === 'eraser' || tool === 'comment' ? 'shape' : tool
  return { ...PLAIN, kind, marker: tool === 'marker', ...look, ...part }
}
