import { bounds, centre } from '../model/geometry.ts'
import type { Pen } from '../draw/paint.ts'
import { rectToScreen, toScreen, type View } from '../draw/view.ts'
import type { Desk } from './desk.ts'
import { boxCorners, frameOf, type Placed } from './handles.ts'
import type { Peers } from './peers.ts'

const GUIDE = '#e5484d'
const RUB = 10

export type Tints = { readonly tint: string; readonly paper: string }

function grip(pen: Pen, { grip: { kind }, at: { x, y } }: Placed, isTouch: boolean, { tint, paper }: Tints): void {
  const size = isTouch ? 8 : 5
  pen.beginPath()
  pen.fillStyle = kind === 'grow' || kind === 'bend' ? tint : paper
  pen.strokeStyle = tint
  pen.lineWidth = 1.5
  if (kind === 'size') pen.roundRect(x - size, y - size, size * 2, size * 2, 2.5)
  else pen.arc(x, y, kind === 'grow' ? 4 : kind === 'bend' ? 4 : size, 0, Math.PI * 2)
  if (kind === 'bend' || kind === 'grow') pen.globalAlpha = 0.55
  pen.fill()
  pen.globalAlpha = 1
  if (kind !== 'grow' && kind !== 'bend') pen.stroke()
}

function selection(pen: Pen, desk: Desk, view: View, isTouch: boolean, tints: Tints): void {
  const { editor } = desk
  const { chosen, isMoving } = editor.state
  pen.strokeStyle = tints.tint
  pen.lineWidth = 1
  if (chosen.size > 1 && chosen.size <= 300) {
    pen.globalAlpha = 0.6
    for (const thing of editor.chosen) {
      const rect = rectToScreen(bounds(editor.stage.find(thing.id) ?? thing, editor.stage.find), view)
      pen.strokeRect(rect.x - 1, rect.y - 1, rect.w + 2, rect.h + 2)
    }
    pen.globalAlpha = 1
  }
  const frame = frameOf(editor, isTouch)
  if (!frame) return
  pen.lineWidth = 1.5
  if (!frame.line) {
    pen.beginPath()
    boxCorners(frame, view).forEach(({ x, y }, at) => (at === 0 ? pen.moveTo(x, y) : pen.lineTo(x, y)))
    pen.closePath()
    pen.stroke()
  }
  if (!isMoving) for (const placed of frame.grips) grip(pen, placed, isTouch, tints)
}

export function overlay(desk: Desk, peers: Peers, isTouch: () => boolean, tints: () => Tints): (pen: Pen, view: View) => void {
  return (pen, view) => {
    const { marks, editor } = desk
    const colours = tints()
    const target = marks.target === null ? undefined : editor.stage.find(marks.target)
    if (target) {
      const rect = rectToScreen(target, view)
      const { x, y } = centre(rect)
      pen.save()
      pen.translate(x, y)
      pen.rotate(target.angle)
      pen.strokeStyle = colours.tint
      pen.lineWidth = 2.5
      pen.beginPath()
      pen.roundRect(-rect.w / 2 - 4, -rect.h / 2 - 4, rect.w + 8, rect.h + 8, 6)
      pen.stroke()
      pen.restore()
    }
    peers.under(pen, view)
    selection(pen, desk, view, isTouch(), colours)
    if (marks.box) {
      const { x, y, w, h } = rectToScreen(marks.box, view)
      pen.fillStyle = colours.tint
      pen.globalAlpha = 0.1
      pen.fillRect(x, y, w, h)
      pen.globalAlpha = 1
      pen.lineWidth = 1
      pen.strokeRect(x, y, w, h)
    }
    pen.strokeStyle = GUIDE
    pen.lineWidth = 1
    for (const { isWide, at, from, to } of marks.guides) {
      const [first, last] = isWide ? [toScreen({ x: from, y: at }, view), toScreen({ x: to, y: at }, view)] : [toScreen({ x: at, y: from }, view), toScreen({ x: at, y: to }, view)]
      pen.beginPath()
      pen.moveTo(first.x, first.y)
      pen.lineTo(last.x, last.y)
      pen.stroke()
    }
    if (marks.rubbed) {
      const { x, y } = toScreen(marks.rubbed, view)
      pen.beginPath()
      pen.arc(x, y, RUB, 0, Math.PI * 2)
      pen.strokeStyle = colours.tint
      pen.stroke()
    }
    peers.over(pen, view)
  }
}
