import type { Area, Frame, Thing } from '../types.ts'
import { drawCells, type Sight } from './cells.ts'
import type { Theme } from './colours.ts'
import { drawHeads } from './heads.ts'
import { drawLeaves } from './leaves.ts'
import { frameOf, quarters, type Lens, type Quarter } from './lens.ts'
import { drawThing, type Drawings } from './objects.ts'

type Pen = CanvasRenderingContext2D

export type Ringed = { area: Area; colour: string; fill?: string; dashed?: boolean; width?: number }

export type Scene = {
  lens: Lens
  theme: Theme
  areas: readonly Area[]
  active: Frame
  rings: readonly Ringed[]
  arrows: readonly { from: Frame; to: Frame; error: boolean }[]
  handle: boolean
  hidden: number | null
  drawings: Drawings
  revision: number
  moved: { thing: Thing; frame: Frame } | null
  writing?: number | null
}

const EDGES = {
  de: (header: boolean) => (header ? 'Kopfzeile hinzufügen' : 'Fußzeile hinzufügen'),
  en: (header: boolean) => (header ? 'Add header' : 'Add footer'),
}

const placed = ({ offset, zoom }: Sight, [x, y, width, height]: Frame): Frame => {
  const left = Math.round(offset[0] + x * zoom)
  const top = Math.round(offset[1] + y * zoom)
  return [left, top, Math.round(offset[0] + (x + width) * zoom) - left, Math.round(offset[1] + (y + height) * zoom) - top]
}

function ring(pen: Pen, [x, y, width, height]: Frame, colour: string, thick: number, dashed: boolean): void {
  pen.strokeStyle = colour
  pen.lineWidth = thick
  pen.setLineDash(dashed ? [5, 3] : [])
  pen.strokeRect(x - 0.5, y - 0.5, width, height)
  pen.setLineDash([])
}

function selection(pen: Pen, scene: Scene, sight: Sight): void {
  const { lens, areas, active, theme, handle } = scene
  const frames = areas.map((area) => frameOf(lens.window, area)).filter((frame) => frame !== null)
  const inside = placed(sight, active)
  const many = areas.length > 1 || (areas[0] && (areas[0][0] !== areas[0][2] || areas[0][1] !== areas[0][3]))
  if (many) {
    pen.save()
    pen.beginPath()
    pen.rect(-10, -10, 1e5, 1e5)
    pen.rect(...inside)
    pen.clip('evenodd')
    pen.fillStyle = theme.dark ? 'rgb(143 176 255 / 20%)' : 'rgb(47 98 201 / 13%)'
    for (const frame of frames) pen.fillRect(...placed(sight, frame))
    pen.restore()
  }
  const last = frames.at(-1)
  for (const frame of frames) ring(pen, placed(sight, frame), theme.tint, frames.length > 1 ? 1 : 2, false)
  if (frames.length > 1) ring(pen, inside, theme.tint, 1, false)
  if (!last || !handle || frames.length !== 1) return
  const [x, y, width, height] = placed(sight, last)
  pen.fillStyle = theme.tint
  pen.strokeStyle = theme.paper
  pen.lineWidth = 1.5
  pen.fillRect(x + width - 4, y + height - 4, 7, 7)
  pen.strokeRect(x + width - 4.5, y + height - 4.5, 8, 8)
}

function sheets(pen: Pen, { lens, theme }: Scene, sight: Sight): void {
  const { pages } = lens.window
  if (pages.length === 0) return
  pen.save()
  pen.beginPath()
  pen.rect(...sight.clip)
  for (const page of pages) pen.rect(...placed(sight, page))
  pen.fillStyle = theme.dark ? 'rgb(0 0 0 / 45%)' : 'rgb(120 120 130 / 28%)'
  pen.fill('evenodd')
  pen.textAlign = 'center'
  pages.forEach((page, at) => {
    const [x, y, width, height] = placed(sight, page)
    ring(pen, [x, y, width, height], '#2f62c9', 2, false)
    pen.fillStyle = theme.dark ? 'rgb(255 255 255 / 16%)' : 'rgb(20 20 30 / 13%)'
    pen.font = `600 ${Math.max(18, Math.min(64, width / 9))}px Inter, sans-serif`
    pen.fillText(`${document.documentElement.lang.startsWith('de') ? 'Seite' : 'Page'} ${at + 1}`, x + width / 2, y + height / 2)
  })
  pen.restore()
}

function arrows(pen: Pen, scene: Scene, sight: Sight): void {
  for (const { from, to, error } of scene.arrows) {
    const [x0, y0, w0, h0] = placed(sight, from)
    const [x1, y1, w1, h1] = placed(sight, to)
    const start = [x0 + Math.min(w0 / 2, 40), y0 + Math.min(h0 / 2, 14)] as const
    const end = [x1 + Math.min(w1 / 2, 40), y1 + h1 / 2] as const
    const colour = error ? '#c62f2f' : scene.theme.tint
    if (w0 > 80 || h0 > 24) ring(pen, [x0, y0, w0, h0], colour, 1, false)
    pen.strokeStyle = colour
    pen.fillStyle = colour
    pen.lineWidth = 1.5
    pen.beginPath()
    pen.moveTo(...start)
    pen.lineTo(...end)
    pen.stroke()
    pen.beginPath()
    pen.arc(...start, 3, 0, Math.PI * 2)
    pen.fill()
    const turn = Math.atan2(end[1] - start[1], end[0] - start[0])
    pen.beginPath()
    pen.moveTo(...end)
    pen.lineTo(end[0] - 9 * Math.cos(turn - 0.4), end[1] - 9 * Math.sin(turn - 0.4))
    pen.lineTo(end[0] - 9 * Math.cos(turn + 0.4), end[1] - 9 * Math.sin(turn + 0.4))
    pen.fill()
  }
}

export function drawThings(pen: Pen, things: readonly Thing[], sight: Sight, sheet: number, { drawings, revision, moved, writing = null }: Pick<Scene, 'drawings' | 'revision' | 'moved' | 'writing'>): void {
  for (const thing of things) {
    const own = moved && moved.thing.kind === thing.kind && moved.thing.id === thing.id ? { ...thing, frame: moved.frame } : thing
    const [x, y, width, height] = own.frame
    const [left, top] = [sight.offset[0] + x * sight.zoom, sight.offset[1] + y * sight.zoom]
    if (left > sight.clip[0] + sight.clip[2] || top > sight.clip[1] + sight.clip[3] || left + width * sight.zoom < sight.clip[0] || top + height * sight.zoom < sight.clip[1]) continue
    pen.save()
    pen.translate(left, top)
    pen.scale(sight.zoom, sight.zoom)
    drawThing(pen, own.kind === 'shape' && own.id === writing ? { ...own, title: null } : own, sight.theme, drawings, sheet, revision)
    pen.restore()
  }
}

function quarter(pen: Pen, scene: Scene, { clip, offset }: Quarter): void {
  const { lens, theme } = scene
  const { window, zoom } = lens
  const sight: Sight = { offset, clip, zoom, theme, printing: false, hidden: scene.hidden }
  pen.save()
  pen.beginPath()
  pen.rect(...clip)
  pen.clip()
  pen.fillStyle = theme.paper
  pen.fillRect(...clip)
  drawCells(pen, window, sight)
  for (const { area, colour, fill, dashed, width } of scene.rings) {
    const frame = frameOf(window, area)
    if (!frame) continue
    const at = placed(sight, frame)
    if (fill) {
      pen.fillStyle = fill
      pen.fillRect(...at)
    }
    ring(pen, at, colour, width ?? 2, dashed === true)
  }
  sheets(pen, scene, sight)
  selection(pen, scene, sight)
  drawThings(pen, window.objects, sight, window.sheet, scene)
  arrows(pen, scene, sight)
  if (window.paper) drawLeaves(pen, window.paper, { sight, theme, hint: EDGES[document.documentElement.lang.startsWith('de') ? 'de' : 'en'] })
  pen.restore()
}

export function drawScene(pen: Pen, scene: Scene): void {
  const { lens, theme } = scene
  const { window, zoom, size, heads } = lens
  pen.textBaseline = 'alphabetic'
  for (const part of quarters(lens)) quarter(pen, scene, part)
  pen.fillStyle = theme.dark ? '#6b6b75' : '#a3a3ab'
  if (window.frozen[0]) pen.fillRect(heads[0], Math.round(heads[1] + window.frozen[0] * zoom) - 1, size[0], 1)
  if (window.frozen[1]) pen.fillRect(Math.round(heads[0] + window.frozen[1] * zoom) - 1, heads[1], 1, size[1])
  if (heads[0] || heads[1]) drawHeads(pen, lens, scene.areas, theme)
}
