export type Box = readonly [x: number, y: number, width: number, height: number]
export type Point = readonly [x: number, y: number]
export type Bytes = Uint8Array<ArrayBuffer>
export type Part = { page: number; boxes: Box[] }
export type Goal = { page: number; y: number } | { url: string } | { refused: string; name?: string }

export type SheetInfo = { width: number; height: number; label: string | null; turned: number }
export type Bookmark = { title: string; to: Goal | null; open: boolean; bold: boolean; italic: boolean; color: string | null; children: Bookmark[] }
export type Comment = {
  page: number
  index: number
  kind: string
  author: string | null
  text: string | null
  changed: string | null
  name: string | null
  answers: { page: number; index: number } | null
  grouped: boolean
  box: Box
  color: string | null
  state: string | null
  quads: Box[]
  points: Point[]
  locked: boolean
  intent: string | null
  filled: boolean
}
export type Link = { page: number; index: number; boxes: Box[]; to: Goal }
export type FieldPlace = { place: number; page: number; box: Box; on: string | null; chosen: boolean; hidden: boolean; round: boolean }
export type Rule = { kind: 'free' | 'number' | 'percent' | 'date' | 'time' | 'mask'; pattern: string | null; comma: boolean; least: number | null; most: number | null; decimals: number; unit: string; ahead: boolean }
export type Way = 'sum' | 'product' | 'average' | 'least' | 'most'
export type Works = { by: 'fields'; way: Way; of: string[] } | { by: 'formula'; text: string } | null
export type Field = {
  name: string
  kind: 'text' | 'check' | 'radio' | 'button' | 'choice' | 'list' | 'signature'
  signed: boolean
  value: string[]
  reads: string | null
  rule: Rule | null
  works: Works
  script: boolean
  hint: string | null
  places: FieldPlace[]
  options: { value: string; name: string }[]
  most: number | null
  color: string | null
  readOnly: boolean
  needed: boolean
  manyLines: boolean
  secret: boolean
  editable: boolean
  several: boolean
  comb: boolean
}
export type Attached = { name: string; about: string | null; size: number | null; source: { key: string } | { page: number; index: number } }
export type About = { title: string | null; author: string | null; subject: string | null; keywords: string | null; creator: string | null; producer: string | null; version: string; size: number; locked: boolean; tagged: boolean; scripts: boolean; layoutForm: boolean; warnings: string[]; fonts: { name: string; kind: string; embedded: boolean; instead: string | null }[] }
export type Allows = Record<'change' | 'comment' | 'fill' | 'arrange' | 'extract' | 'copy' | 'print' | 'protect', boolean>
export type Standing = { changed: boolean; undo: boolean; redo: boolean; signed: boolean; readOnly: string | null; redactions: number; allows: Allows; protected: { method: string; owner: boolean } | null }
export type View = { pages: SheetInfo[]; bookmarks: Bookmark[]; comments: Comment[]; links: Link[]; fields: Field[]; attachments: Attached[]; about: About; start: Goal | null; state?: Standing }
export type Notice = { kind: 'undrawn'; letter: string; page: number } | { kind: 'backdrops'; pages: number[] } | { kind: 'elsewhere'; bookmarks: number; attachments: number; comments: number; unsearched: number } | { kind: 'standard' } | { kind: 'stays' }
export type Acted = { changed: boolean; redraw: number[] | null; notices: Notice[]; view: View; replaced?: number; cleaned?: number[] }

export type Look = { color?: string; fill?: string | null; opacity?: number; width?: number }
export type Order = { on: 'comment' | 'form' | 'sheet' | 'content' | 'mark' | 'file' | 'access' | 'press' | 'scan'; do: string } & Record<string, unknown>
export type Spot = { page: number; x: number; y: number }
export type Chosen = { parts: Part[]; text: string }
export type Hit = { page: number; before: string; words: string; after: string; boxes: Box[] }

export type TextBlock = { block: number; text: string; lines?: string; box: Box; font: string; size: number; bold: boolean; italic: boolean; color: string; turned: number; fixed: boolean }
export type Picture = { index: number; box: Box; group: boolean }
export type Content = { blocks: TextBlock[]; pictures: Picture[] }
export type Piece = { page: number; kind: 'text' | 'picture' | 'link'; at: number }
export type Letters = { size?: number; color?: string; align?: 'left' | 'center' | 'right' | 'justify'; bold?: boolean; italic?: boolean; face?: 'sans' | 'serif' | 'mono'; by?: Point; width?: number }
export type FieldKind = 'text' | 'date' | 'check' | 'radio' | 'choice' | 'list' | 'signature'
export type Change = { kind: string; before: string; after: string; page: number; oldPage: number; boxes: Box[] }
export type Compared = { changes: Change[]; oldWords: number; newWords: number }

export type Tool = 'select' | 'hand' | 'note' | 'highlight' | 'underline' | 'strike' | 'draw' | 'erase' | 'text' | 'rectangle' | 'oval' | 'line' | 'arrow' | 'sign' | 'stamp' | 'type' | 'check' | 'cross' | 'dot' | 'cover' | 'field' | 'content' | 'addText' | 'link' | 'crop' | 'distance' | 'perimeter' | 'area' | 'gauge'

export const reached = (to: Goal | null): to is { page: number; y: number } => to !== null && 'page' in to
export const sameComment = (a: { page: number; index: number }, b: { page: number; index: number } | null): boolean => b !== null && a.page === b.page && a.index === b.index
const SPOT = 0.5

export function keysOf(comments: readonly Comment[]): string[] {
  const named = comments.map(({ page, name }) => (name ? `${page} ${name}` : null))
  const seen = new Set<string | null>()
  const twice = new Set(named.filter((name) => seen.has(name) || !seen.add(name)))
  return comments.map(({ page, index }, at) => (named[at] && !twice.has(named[at]) ? named[at] : `${page}.${index}`))
}

export function foundAgain(was: Comment | undefined, now: readonly Comment[]): Comment | null {
  if (!was) return null
  const like = now.filter(({ page, kind, author, text }) => page === was.page && kind === was.kind && author === was.author && text === was.text)
  const near = ({ box }: Comment) => Math.hypot(box[0] - was.box[0], box[1] - was.box[1]) < SPOT
  return like.find(({ name }) => name !== null && name === was.name) ?? like.find(near) ?? null
}

export const newestOf = (all: readonly Comment[], kind: string, page: number): Comment | null =>
  all.filter((comment) => comment.page === page && comment.kind === kind).reduce<Comment | null>((held, comment) => (held && held.index > comment.index ? held : comment), null)
