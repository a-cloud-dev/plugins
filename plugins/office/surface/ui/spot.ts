export type Room = Readonly<Record<'left' | 'top' | 'right' | 'bottom' | 'width' | 'height', number>>
export type Spot = { left: number; top: number; maxHeight: number }

const EDGE = 8
const GAP = 2

export function spotOf(anchor: Room, box: Room, screen: { width: number; height: number }, side = false): Spot {
  const left = Math.max(EDGE, Math.min(side ? anchor.right : anchor.left, screen.width - box.width - EDGE))
  const top = side ? anchor.top : anchor.bottom + GAP
  const end = side ? screen.height - EDGE : anchor.top - GAP
  const [below, above] = [screen.height - top - EDGE, end - EDGE]
  if (box.height <= below || below >= above) return { left, top, maxHeight: below }
  const maxHeight = Math.min(box.height, above)
  return { left, top: end - maxHeight, maxHeight }
}
