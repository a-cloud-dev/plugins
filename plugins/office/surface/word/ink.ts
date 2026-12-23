import type { Params } from '../core/session.ts'
import { coalesced } from '../core/coalesced.ts'
import type { WordSession } from './session.ts'

export type Pen = 'pen' | 'pencil' | 'highlighter'
export type InkTool = Pen | 'eraser' | 'lasso'
export type Point = readonly [x: number, y: number]
export type Looped = { page: number; box: readonly [x: number, y: number, w: number, h: number] }
export type Ink = { tool: InkTool | null; pens: Readonly<Record<Pen, { color: string; width: number }>>; shapes: boolean; looped: Looped | null }

export const NO_INK: Ink = { tool: null, pens: { pen: { color: '1F2937', width: 1.5 }, pencil: { color: '6B7280', width: 1 }, highlighter: { color: 'FFE600', width: 14 } }, shapes: false, looped: null }

export const isPen = (tool: InkTool | null): tool is Pen => tool === 'pen' || tool === 'pencil' || tool === 'highlighter'

export const boundsOf = (points: readonly Point[]): Looped['box'] => {
  const xs = points.map(([x]) => x)
  const ys = points.map(([, y]) => y)
  const [left, top] = [Math.min(...xs), Math.min(...ys)]
  return [left, top, Math.max(...xs) - left, Math.max(...ys) - top]
}

export const inside = ({ box: [x, y, w, h] }: Looped, [px, py]: Point): boolean => px >= x && py >= y && px <= x + w && py <= y + h

export const thinned = (points: readonly Point[], apart: number): Point[] => {
  const kept: Point[] = []
  for (const point of points) {
    const last = kept.at(-1)
    if (!last || Math.hypot(point[0] - last[0], point[1] - last[1]) >= apart) kept.push(point)
  }
  const end = points.at(-1)
  if (end && kept.at(-1) !== end) kept.push(end)
  return kept
}

export const eraserOf = (session: WordSession) => coalesced(({ page, x, y }: { page: number; x: number; y: number }) => session.tried('draw.erase', { page, x, y }))

export function inkActions(session: WordSession, ink: Ink, setInk: (ink: Ink) => void): Record<string, (params: Params) => void> {
  const take = (tool: InkTool | null) => {
    if (ink.looped) void session.run('draw.lasso', { clear: true })
    setInk({ ...ink, tool: tool === ink.tool ? null : tool, looped: null })
  }
  return {
    ink: ({ tool }) => take((tool ?? null) as InkTool | null),
    inkLook: ({ color, width }) => {
      if (ink.looped && color) return void session.run('draw.lassoColor', { color })
      const pen = isPen(ink.tool) ? ink.tool : 'pen'
      const held = ink.pens[pen]
      setInk({ ...ink, tool: pen, looped: null, pens: { ...ink.pens, [pen]: { color: String(color ?? held.color), width: Number(width ?? held.width) } } })
    },
    inkShapes: () => {
      void session.run('draw.inkToShape', { value: !ink.shapes })
      setInk({ ...ink, shapes: !ink.shapes })
    },
    inkDelete: () => {
      void session.run('draw.lassoDelete')
      setInk({ ...ink, looped: null })
    },
  }
}
