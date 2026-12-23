import { FLAG, type Extra } from '../types.ts'
import type { Theme } from './colours.ts'
import type { Room } from './text.ts'

const RED = '#c62f2f'
const AMBER = '#e0a100'
const GREEN = '#2c8a4b'
const GREY = '#8a8a93'

type Pen = CanvasRenderingContext2D

const RAMP: Record<number, readonly string[]> = { 3: [RED, AMBER, GREEN], 4: [RED, AMBER, '#8bb23a', GREEN], 5: [RED, '#e07a1f', AMBER, '#8bb23a', GREEN] }
const colourOf = (set: string, at: number): string => (/gray/i.test(set) ? GREY : (RAMP[Number(set[0])] ?? RAMP[3])?.[at] ?? GREY)

function arrow(pen: Pen, size: number, turn: number): void {
  pen.rotate(turn)
  pen.beginPath()
  pen.moveTo(0, -size * 0.42)
  pen.lineTo(size * 0.36, 0)
  pen.lineTo(size * 0.13, 0)
  pen.lineTo(size * 0.13, size * 0.42)
  pen.lineTo(-size * 0.13, size * 0.42)
  pen.lineTo(-size * 0.13, 0)
  pen.lineTo(-size * 0.36, 0)
  pen.fill()
}

function bars(pen: Pen, size: number, at: number, count: number, on: string): void {
  const wide = (size * 0.84) / count
  for (let bar = 0; bar < count; bar += 1) {
    const high = ((bar + 1) / count) * size * 0.8
    pen.fillStyle = bar <= at ? on : '#d2d2d8'
    pen.fillRect(-size * 0.42 + bar * wide, size * 0.4 - high, wide * 0.78, high)
  }
}

function pie(pen: Pen, size: number, part: number): void {
  pen.strokeStyle = GREY
  pen.fillStyle = GREY
  pen.beginPath()
  pen.arc(0, 0, size * 0.4, 0, Math.PI * 2)
  pen.stroke()
  pen.beginPath()
  pen.moveTo(0, 0)
  pen.arc(0, 0, size * 0.4, -Math.PI / 2, -Math.PI / 2 + Math.PI * 2 * part)
  pen.fill()
}

function sign(pen: Pen, size: number, at: number, bare: boolean): void {
  if (!bare) {
    pen.beginPath()
    pen.arc(0, 0, size * 0.44, 0, Math.PI * 2)
    pen.fill()
    pen.strokeStyle = '#ffffff'
  } else pen.strokeStyle = pen.fillStyle
  const far = size * (bare ? 0.32 : 0.2)
  pen.lineWidth = size * 0.13
  pen.beginPath()
  if (at === 2) {
    pen.moveTo(-far, 0)
    pen.lineTo(-far * 0.2, far * 0.8)
    pen.lineTo(far, -far * 0.8)
  } else if (at === 0) {
    pen.moveTo(-far, -far)
    pen.lineTo(far, far)
    pen.moveTo(far, -far)
    pen.lineTo(-far, far)
  } else {
    pen.moveTo(0, -far)
    pen.lineTo(0, far * 0.35)
    pen.moveTo(0, far * 0.8)
    pen.lineTo(0, far * 1.05)
  }
  pen.stroke()
}

export function drawIcon(pen: Pen, set: string, at: number, x: number, y: number, size: number): void {
  const count = Number(set[0]) || 3
  pen.save()
  pen.translate(x + size / 2, y + size / 2)
  pen.fillStyle = colourOf(set, at)
  if (/arrow|triangle/i.test(set)) arrow(pen, size, Math.PI * (1 - at / (count - 1)))
  else if (/rating|boxes/i.test(set)) bars(pen, size, at, count, '#3b6fd4')
  else if (/quarter/i.test(set)) pie(pen, size, at / (count - 1))
  else if (/symbol/i.test(set)) sign(pen, size, at, set.endsWith('2'))
  else if (/star/i.test(set)) pie(pen, size, at / (count - 1))
  else {
    pen.beginPath()
    pen.arc(0, 0, size * 0.42, 0, Math.PI * 2)
    pen.fill()
  }
  pen.restore()
}

export function drawBar(pen: Pen, [part, colour, gradient]: NonNullable<Extra['bar']>, room: Room, theme: Theme): void {
  const width = (room.width - 4) * Math.min(1, Math.max(0, part))
  if (width < 0.5) return
  const fill = gradient ? pen.createLinearGradient(room.x, 0, room.x + width + 2, 0) : null
  fill?.addColorStop(0, colour)
  fill?.addColorStop(1, theme.dark ? `${colour}55` : `${colour}33`)
  pen.globalAlpha = theme.dark ? 0.6 : 0.85
  pen.fillStyle = fill ?? colour
  pen.fillRect(room.x + 2, room.y + 2, width, room.height - 4)
  pen.globalAlpha = 1
}

export const FILTER_SIZE = 17

export function filterRoom(room: Room, zoom: number): Room {
  const size = Math.min(FILTER_SIZE * zoom, room.width, room.height)
  return { x: room.x + room.width - size - 1, y: room.y + room.height - size - 1, width: size, height: size }
}

function drawFilter(pen: Pen, room: Room, on: boolean, theme: Theme, zoom: number): void {
  const { x, y, width: size } = filterRoom(room, zoom)
  pen.fillStyle = theme.head
  pen.strokeStyle = theme.line
  pen.lineWidth = 1
  pen.fillRect(x, y, size, size)
  pen.strokeRect(x + 0.5, y + 0.5, size - 1, size - 1)
  pen.fillStyle = on ? theme.tint : theme.headInk
  const [cx, cy, far] = [x + size / 2, y + size / 2, size * 0.24]
  pen.beginPath()
  if (on) {
    pen.moveTo(cx - far * 1.2, cy - far)
    pen.lineTo(cx + far * 1.2, cy - far)
    pen.lineTo(cx + far * 0.3, cy + far * 0.1)
    pen.lineTo(cx + far * 0.3, cy + far * 1.2)
    pen.lineTo(cx - far * 0.3, cy + far * 0.7)
    pen.lineTo(cx - far * 0.3, cy + far * 0.1)
  } else {
    pen.moveTo(cx - far, cy - far * 0.5)
    pen.lineTo(cx + far, cy - far * 0.5)
    pen.lineTo(cx, cy + far * 0.7)
  }
  pen.fill()
}

function drawBox(pen: Pen, room: Room, on: boolean, theme: Theme, zoom: number): void {
  const size = Math.min(14 * zoom, room.height - 2)
  const x = Math.round(room.x + (room.width - size) / 2) + 0.5
  const y = Math.round(room.y + (room.height - size) / 2) + 0.5
  pen.lineWidth = Math.max(1, zoom)
  pen.strokeStyle = on ? theme.tint : theme.headInk
  pen.fillStyle = theme.tint
  pen.beginPath()
  pen.roundRect(x, y, size, size, 3 * zoom)
  if (on) pen.fill()
  pen.stroke()
  if (!on) return
  pen.strokeStyle = theme.paper
  pen.lineWidth = 1.8 * zoom
  pen.beginPath()
  pen.moveTo(x + size * 0.24, y + size * 0.52)
  pen.lineTo(x + size * 0.43, y + size * 0.7)
  pen.lineTo(x + size * 0.76, y + size * 0.3)
  pen.stroke()
}

export function drawMarks(pen: Pen, flags: number, room: Room, theme: Theme, zoom: number, printing: boolean): void {
  if (flags & FLAG.box) drawBox(pen, room, (flags & FLAG.ticked) > 0, theme, zoom)
  if (printing) return
  if (flags & FLAG.filter) drawFilter(pen, room, (flags & FLAG.filtered) > 0, theme, zoom)
  if (flags & FLAG.comment) {
    const size = 7 * zoom
    pen.fillStyle = '#d6452b'
    pen.beginPath()
    pen.moveTo(room.x + room.width - size, room.y)
    pen.lineTo(room.x + room.width, room.y)
    pen.lineTo(room.x + room.width, room.y + size)
    pen.fill()
  }
}
