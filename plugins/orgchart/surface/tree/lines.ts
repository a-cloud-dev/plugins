import type { Camera } from './camera.ts'
import { CARD, type Drawing, type Lines, type Placed } from './layout.ts'

export type Look = { line: string; card: string; strong: string; stripe: (department: string) => string }
type Box = { left: number; top: number; right: number; bottom: number }

export const FAR = 0.45

export const seen = (camera: Camera, margin = 0): Box => {
  const start = camera.toWorld(-margin, -margin)
  const end = camera.toWorld(camera.width + margin, camera.height + margin)
  return { left: start.x, top: start.y, right: end.x, bottom: end.y }
}

export const isSeen = ({ x, y }: Placed, box: Box): boolean => x < box.right && x + CARD.width > box.left && y < box.bottom && y + CARD.height > box.top

function trace(context: CanvasRenderingContext2D, one: Lines, box: Box): void {
  context.moveTo(one.x, one.top)
  context.lineTo(one.x, one.bus)
  context.moveTo(one.left, one.bus)
  context.lineTo(one.right, one.bus)
  for (const x of one.drops) {
    if (x < box.left || x > box.right) continue
    context.moveTo(x, one.bus)
    context.lineTo(x, one.bus + (one.bus - one.top))
  }
  for (const bend of one.bends) {
    if (bend.x > box.right || bend.x + CARD.width < box.left) continue
    context.moveTo(bend.x, bend.from)
    context.lineTo(bend.x, bend.to)
    for (const tick of bend.ticks) {
      context.moveTo(bend.x, tick.y)
      context.lineTo(tick.x, tick.y)
    }
  }
}

function dotted(context: CanvasRenderingContext2D, from: Placed, to: Placed): void {
  const middle = (one: Placed) => ({ x: one.x + CARD.width / 2, y: one.y + CARD.height / 2 })
  const [start, end] = [middle(from), middle(to)]
  const bow = Math.max(60, Math.abs(end.x - start.x) / 3)
  context.moveTo(start.x, start.y)
  context.bezierCurveTo(start.x, start.y - bow, end.x, end.y + bow, end.x, end.y)
}

export function drawLines(canvas: HTMLCanvasElement, camera: Camera, drawing: Drawing, look: Look, chosen: Placed | undefined): void {
  const context = canvas.getContext('2d')
  if (!context) return
  const density = devicePixelRatio
  const [width, height] = [Math.round(camera.width * density), Math.round(camera.height * density)]
  if (canvas.width !== width || canvas.height !== height) Object.assign(canvas, { width, height })
  context.setTransform(1, 0, 0, 1, 0, 0)
  context.clearRect(0, 0, width, height)
  context.setTransform(camera.scale * density, 0, 0, camera.scale * density, camera.x * density, camera.y * density)
  const box = seen(camera, 20)
  context.lineWidth = Math.max(1.5, 1 / camera.scale)
  context.strokeStyle = look.line
  context.beginPath()
  for (const one of drawing.lines) if (one.left < box.right && one.right + CARD.width > box.left && one.top < box.bottom && one.bottom > box.top) trace(context, one, box)
  context.stroke()
  const second = chosen?.seat.second ? drawing.at.get(chosen.seat.second.id) : undefined
  if (chosen && second) {
    context.setLineDash([6, 5])
    context.strokeStyle = look.strong
    context.beginPath()
    dotted(context, chosen, second)
    context.stroke()
    context.setLineDash([])
  }
  if (camera.scale >= FAR) return
  for (const one of drawing.places) {
    if (!isSeen(one, box)) continue
    context.fillStyle = look.card
    context.fillRect(one.x, one.y, CARD.width, CARD.height)
    context.fillStyle = look.stripe(one.seat.department)
    context.fillRect(one.x, one.y, CARD.width, 14)
  }
}
