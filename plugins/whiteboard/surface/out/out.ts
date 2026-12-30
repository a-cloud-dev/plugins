import { measurer } from '../draw/measure.ts'
import { paper } from '../draw/colour.ts'
import type { Shown } from '../draw/paint.ts'
import type { Thing } from '../model/thing.ts'
import type { Session } from '../tools/session.ts'
import { drawn, packed, within, type Drawing } from './picture.ts'
import { pages, whole, type Piece } from './pieces.ts'
import { printed } from './print.ts'
import { SAFE_PICTURE, svgOf } from './svg.ts'

export const WAYS = ['png', 'svg', 'pdf', 'print'] as const
export type Way = (typeof WAYS)[number]

const SHARP = 2
const TYPES = { png: 'image/png', svg: 'image/svg+xml', pdf: 'application/pdf' } as const

export const wayOf = (data: unknown): Way | null => WAYS.find((way) => data === `out ${way}`) ?? null

async function loaded({ pictures }: Session, things: readonly Thing[]): Promise<ReadonlyMap<string, Shown>> {
  const keys = [...new Set(things.flatMap(({ picture }) => picture ?? []))]
  const found = await Promise.all(keys.map(async (key) => [key, await pictures.ready(key)] as const))
  return new Map(found.flatMap(([key, shown]) => (shown ? [[key, shown] as const] : [])))
}

const jpegs = (drawing: Drawing, pieces: readonly Piece[]): Promise<(readonly [Piece, Blob])[]> =>
  pieces.reduce<Promise<(readonly [Piece, Blob])[]>>(async (before, piece) => {
    const made = await before
    const blob = await packed(drawn(drawing, piece, SHARP), 'image/jpeg')
    return blob ? [...made, [piece, blob]] : made
  }, Promise.resolve([]))

async function pdf(session: Session, drawing: Drawing, pieces: readonly Piece[]): Promise<Blob> {
  const { pdfOf } = await import('./pdf.ts')
  const made = await jpegs(drawing, pieces)
  const sheets = await Promise.all(made.map(async ([piece, blob]) => ({ piece, jpeg: await blob.arrayBuffer(), things: within(drawing, piece) })))
  return new Blob([await pdfOf(sheets, session.area.data.name.replace(/\.excalidraw$/i, ''), measurer())], { type: TYPES.pdf })
}

function redrawn({ image, w, h }: Shown): string {
  const canvas = document.createElement('canvas')
  canvas.width = w
  canvas.height = h
  canvas.getContext('2d')?.drawImage(image, 0, 0, w, h)
  return canvas.toDataURL('image/png')
}

function urlOf(key: string, url: string | undefined, shown: ReadonlyMap<string, Shown>): string | null {
  if (url !== undefined && SAFE_PICTURE.test(url)) return url
  const held = shown.get(key)
  return held ? redrawn(held) : null
}

function svg({ pictures, stage }: Session, { things, paper: ground, pictures: shown }: Drawing, piece: Piece): Blob {
  const { find, measure, label } = stage.scene(1)
  return new Blob([svgOf(things, piece, ground, { find, measure, label, picture: (key) => urlOf(key, pictures.urls.get(key), shown) })], { type: TYPES.svg })
}

async function made(session: Session, way: Way, drawing: Drawing): Promise<Blob | null> {
  const { stage, area } = session
  const { things } = drawing
  if (way === 'pdf') return pdf(session, drawing, pages(stage, things))
  if (way === 'print') {
    const all = await jpegs(drawing, pages(stage, things))
    await printed(area, all.map(([{ rect }, blob]) => ({ blob, w: rect.w, h: rect.h })))
    return null
  }
  const piece = whole(things, (thing) => stage.bounds(thing))
  if (!piece) return null
  return way === 'svg' ? svg(session, drawing, piece) : packed(drawn(drawing, piece, SHARP), TYPES.png)
}

export async function out(session: Session, way: Way, chosen: readonly Thing[] = []): Promise<void> {
  const { stage, area, board, tell, extra } = session
  const ids = new Set(chosen.map(({ id }) => id))
  const things = stage.row().filter(({ id }) => ids.size === 0 || ids.has(id))
  if (things.length === 0) return tell('nothing')
  tell('making')
  const pictures = await loaded(session, things)
  if (things.some(({ picture }) => picture !== null && !pictures.has(picture))) return tell('missing')
  const ground = typeof board.meta.paper === 'string' ? board.meta.paper : '#ffffff'
  const blob = await made(session, way, { stage, things, pictures, paper: paper(ground, false) }).catch(() => undefined)
  if (blob === undefined) return tell('unmade')
  if (way === 'print' || !blob) return extra.set({ notice: null })
  const upload = await area.upload(`board.${way}`, blob).catch(() => null)
  if (upload === null) return tell('unmade')
  extra.set({ notice: null })
  area.send('export', { upload, way })
}
