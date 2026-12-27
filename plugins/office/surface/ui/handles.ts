export type Box = { x: number; y: number; w: number; h: number }
export type Handle = readonly [horizontal: -1 | 0 | 1, vertical: -1 | 0 | 1]

export const HANDLES: readonly Handle[] = [[-1, -1], [0, -1], [1, -1], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0]]
const LEAST = 4

export const cursorFor = ([across, down]: Handle): string => (across === 0 ? 'ns-resize' : down === 0 ? 'ew-resize' : across === down ? 'nwse-resize' : 'nesw-resize')

export function resized(box: Box, [across, down]: Handle, dx: number, dy: number, free: boolean): Box {
  let w = Math.max(LEAST, box.w + across * dx)
  let h = Math.max(LEAST, box.h + down * dy)
  if (across && down && !free) {
    const scale = Math.max(w / box.w, h / box.h)
    w = box.w * scale
    h = box.h * scale
  }
  return { x: across < 0 ? box.x + box.w - w : box.x, y: down < 0 ? box.y + box.h - h : box.y, w, h }
}
