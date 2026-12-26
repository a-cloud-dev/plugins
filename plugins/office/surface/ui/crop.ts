export type Rect = { x: number; y: number; w: number; h: number }
export type Edges = readonly [left: number, top: number, right: number, bottom: number]

const LEAST = 6

export const wholeOf = ({ x, y, w, h }: Rect, [left, top, right, bottom]: Edges): Rect => {
  const [wide, high] = [w / (1 - left - right), h / (1 - top - bottom)]
  return { x: x - left * wide, y: y - top * high, w: wide, h: high }
}

export function dragged(rect: Rect, whole: Rect, grip: string, dx: number, dy: number): Rect {
  let [left, top, right, bottom] = [rect.x, rect.y, rect.x + rect.w, rect.y + rect.h]
  const within = (value: number, least: number, most: number) => Math.min(most, Math.max(least, value))
  if (grip === 'move') {
    const x = within(left + dx, whole.x, whole.x + whole.w - rect.w)
    const y = within(top + dy, whole.y, whole.y + whole.h - rect.h)
    return { ...rect, x, y }
  }
  if (grip.includes('w')) left = within(left + dx, whole.x, right - LEAST)
  if (grip.includes('e')) right = within(right + dx, left + LEAST, whole.x + whole.w)
  if (grip.includes('n')) top = within(top + dy, whole.y, bottom - LEAST)
  if (grip.includes('s')) bottom = within(bottom + dy, top + LEAST, whole.y + whole.h)
  return { x: left, y: top, w: right - left, h: bottom - top }
}

export function cutBy(rect: Rect, whole: Rect): Edges {
  const share = (value: number) => Math.max(0, Math.round(value * 1e6) / 1e6)
  return [share((rect.x - whole.x) / whole.w), share((rect.y - whole.y) / whole.h), share((whole.x + whole.w - rect.x - rect.w) / whole.w), share((whole.y + whole.h - rect.y - rect.h) / whole.h)]
}

export const flipped = ([left, top, right, bottom]: Edges, across: boolean, down: boolean): Edges => [across ? right : left, down ? bottom : top, across ? left : right, down ? top : bottom]
