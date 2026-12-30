export type Json = string | number | boolean | null | readonly Json[] | { readonly [key: string]: Json }
export type Plain = { readonly [key: string]: Json }

export const KINDS = ['note', 'shape', 'text', 'line', 'pen', 'picture', 'frame', 'other'] as const
export const FORMS = ['rect', 'round', 'oval', 'diamond', 'triangle', 'hexagon', 'slant', 'star'] as const
export const DASHES = ['solid', 'dashed', 'dotted'] as const
export const ALIGNS = ['left', 'center', 'right'] as const
export const HEADS = ['none', 'arrow', 'dot'] as const
export const ROUTES = ['straight', 'curved', 'elbow'] as const

export type Kind = (typeof KINDS)[number]
export type Form = (typeof FORMS)[number]
export type Dash = (typeof DASHES)[number]
export type Align = (typeof ALIGNS)[number]
export type Head = (typeof HEADS)[number]
export type Route = (typeof ROUTES)[number]

export type Bind = { readonly id: string; readonly fx: number; readonly fy: number }

export type Thing = {
  readonly id: string
  readonly kind: Kind
  readonly x: number
  readonly y: number
  readonly w: number
  readonly h: number
  readonly angle: number
  readonly z: string
  readonly groups: readonly string[]
  readonly frame: string | null
  readonly locked: boolean
  readonly by: string
  readonly form: Form
  readonly stroke: string
  readonly fill: string
  readonly width: number
  readonly dash: Dash
  readonly opacity: number
  readonly text: string
  readonly ink: string
  readonly size: number
  readonly align: Align
  readonly fixed: boolean
  readonly points: readonly number[]
  readonly marker: boolean
  readonly start: Bind | null
  readonly end: Bind | null
  readonly head: Head
  readonly tail: Head
  readonly route: Route
  readonly picture: string | null
  readonly link: string | null
  readonly more: Plain
}

export type Patch = Partial<Omit<Thing, 'id' | 'kind'>>

export const CLEAR = 'transparent'
export const INK = '#1e1e1e'
export const TEXT_SIZE = 20
export const LONGEST_TEXT = 10_000
export const MOST_POINTS = 2000
export const LONGEST_THING = 45_000
export const FAR = 10_000_000

export const PLAIN: Thing = {
  id: '',
  kind: 'shape',
  x: 0,
  y: 0,
  w: 0,
  h: 0,
  angle: 0,
  z: 'a0',
  groups: [],
  frame: null,
  locked: false,
  by: '',
  form: 'rect',
  stroke: INK,
  fill: CLEAR,
  width: 2,
  dash: 'solid',
  opacity: 100,
  text: '',
  ink: INK,
  size: TEXT_SIZE,
  align: 'center',
  fixed: false,
  points: [],
  marker: false,
  start: null,
  end: null,
  head: 'none',
  tail: 'none',
  route: 'straight',
  picture: null,
  link: null,
  more: {},
}

const LETTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789'

export function freshId(length = 14): string {
  return [...crypto.getRandomValues(new Uint8Array(length))].map((byte) => LETTERS[byte % LETTERS.length]).join('')
}

export const round = (value: number): number => Math.round(value * 100) / 100 + 0

export const isBoxed = ({ kind }: Thing): boolean => kind !== 'line' && kind !== 'pen'

export const holdsText = ({ kind }: Thing): boolean => kind === 'note' || kind === 'shape' || kind === 'text' || kind === 'frame'

export function thinned(points: readonly number[], most = MOST_POINTS): readonly number[] {
  const count = points.length / 2
  if (count <= most) return points
  const step = (count - 1) / (most - 1)
  return Array.from({ length: most }, (_, place) => Math.round(place * step)).flatMap((at) => [points[at * 2] ?? 0, points[at * 2 + 1] ?? 0])
}
