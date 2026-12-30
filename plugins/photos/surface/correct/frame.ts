export type Frame = { left: number; top: number; width: number; height: number }
export type Side = 'top' | 'right' | 'bottom' | 'left'
export type Grip = readonly Side[]

export const ALL: Frame = { left: 0, top: 0, width: 1, height: 1 }
export const CORNERS: readonly Grip[] = [['top', 'left'], ['top', 'right'], ['bottom', 'right'], ['bottom', 'left']]
export const EDGES: readonly Grip[] = [['top'], ['right'], ['bottom'], ['left']]
const LEAST = 0.05

const between = (least: number, value: number, most: number) => Math.min(Math.max(least, value), most)

export const isAll = ({ width, height }: Frame): boolean => width > 0.9999 && height > 0.9999

export function moved(frame: Frame, across: number, down: number): Frame {
  return { ...frame, left: between(0, frame.left + across, 1 - frame.width), top: between(0, frame.top + down, 1 - frame.height) }
}

export function pulled(frame: Frame, grip: Grip, across: number, down: number, shape?: number): Frame {
  const [right, bottom] = [frame.left + frame.width, frame.top + frame.height]
  const [isLeft, isTop] = [grip.includes('left'), grip.includes('top')]
  const roomAcross = isLeft ? right : 1 - frame.left
  const roomDown = isTop ? bottom : 1 - frame.top
  const wide = isLeft ? frame.width - across : grip.includes('right') ? frame.width + across : frame.width
  const high = isTop ? frame.height - down : grip.includes('bottom') ? frame.height + down : frame.height
  let width = between(LEAST, wide, roomAcross)
  let height = between(LEAST, high, roomDown)
  if (shape !== undefined) {
    width = between(Math.max(LEAST, LEAST * shape), Math.max(wide, high * shape), Math.min(roomAcross, roomDown * shape))
    height = width / shape
  }
  return { left: isLeft ? right - width : frame.left, top: isTop ? bottom - height : frame.top, width, height }
}

export function shaped(frame: Frame, shape: number): Frame {
  const width = Math.min(1, shape)
  const height = width / shape
  const [middle, centre] = [frame.left + frame.width / 2, frame.top + frame.height / 2]
  return { left: between(0, middle - width / 2, 1 - width), top: between(0, centre - height / 2, 1 - height), width, height }
}

export function turnedRight({ left, top, width, height }: Frame): Frame {
  return { left: 1 - top - height, top: left, width: height, height: width }
}

export type Cut = { x: number; y: number; width: number; height: number }

export function cutOf(frame: Frame, width: number, height: number): Cut {
  const x = Math.round(frame.left * width)
  const y = Math.round(frame.top * height)
  return { x, y, width: between(1, Math.round(frame.width * width), width - x), height: between(1, Math.round(frame.height * height), height - y) }
}
