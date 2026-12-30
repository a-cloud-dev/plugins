import { paper } from '../draw/colour.ts'
import { paint, type Shown } from '../draw/paint.ts'
import type { Stage } from '../draw/stage.ts'
import { grown, meets } from '../model/geometry.ts'
import type { Thing } from '../model/thing.ts'
import type { Piece } from './pieces.ts'

const LONGEST_SIDE = 8000
const MOST_PIXELS = 16_000_000

export type Drawing = { readonly stage: Stage; readonly things: readonly Thing[]; readonly pictures: ReadonlyMap<string, Shown>; readonly paper: string }

export const scaleOf = ({ rect: { w, h } }: Piece, wanted: number): number => Math.min(wanted, LONGEST_SIDE / Math.max(w, h), Math.sqrt(MOST_PIXELS / (w * h)))

export const within = ({ stage, things }: Drawing, { rect }: Piece): readonly Thing[] => things.filter((thing) => meets(grown(stage.bounds(thing), 1), rect))

export function drawn(drawing: Drawing, piece: Piece, wanted: number): HTMLCanvasElement {
  const { rect } = piece
  const scale = scaleOf(piece, wanted)
  const canvas = document.createElement('canvas')
  canvas.width = Math.max(1, Math.round(rect.w * scale))
  canvas.height = Math.max(1, Math.round(rect.h * scale))
  const pen = canvas.getContext('2d')
  if (!pen) return canvas
  pen.setTransform(scale, 0, 0, scale, -rect.x * scale, -rect.y * scale)
  pen.fillStyle = paper(drawing.paper, false)
  pen.fillRect(rect.x, rect.y, rect.w, rect.h)
  const scene = { ...drawing.stage.scene(1), dark: false, editing: null, picture: (key: string) => drawing.pictures.get(key) ?? null }
  for (const thing of within(drawing, piece)) paint(pen, thing, scene)
  return canvas
}

export const packed = (canvas: HTMLCanvasElement, type: 'image/png' | 'image/jpeg'): Promise<Blob | null> => new Promise((done) => canvas.toBlob(done, type, 0.92))
