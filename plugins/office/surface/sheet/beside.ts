type Box = { left: number; top: number; width: number; height: number }

const GAP = 8
const UNDER = 4

export function beside(at: Box, room: readonly [width: number, height: number], card: readonly [width: number, height: number], under = false): { left: number; top: number } {
  const [width, height] = card
  const right = at.left + at.width + GAP
  if (!under && right + width + GAP <= room[0]) return { left: right, top: Math.max(0, Math.min(at.top, room[1] - height - GAP)) }
  const left = Math.max(GAP, Math.min(at.left, room[0] - width - GAP))
  const below = at.top + at.height + UNDER
  return { left, top: below + height <= room[1] ? below : Math.max(0, at.top - height - UNDER) }
}
