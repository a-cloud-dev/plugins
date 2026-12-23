export type Placed = { page: number; left: number; top: number; width: number; height: number }

export const GAP = 16

export function place(pages: readonly (readonly [number, number])[], scale: number): { placed: Placed[]; width: number; height: number } {
  const width = Math.max(0, ...pages.map(([w]) => w * scale))
  let top = GAP
  const placed = pages.map(([w, h], page) => {
    const at = { page, left: (width - w * scale) / 2, top, width: w * scale, height: h * scale }
    top += at.height + GAP
    return at
  })
  return { placed, width, height: top }
}

export function within(placed: readonly Placed[], from: number, to: number): Placed[] {
  let low = 0
  let high = placed.length
  while (low < high) {
    const middle = (low + high) >> 1
    const at = placed[middle]
    if (at && at.top + at.height < from) low = middle + 1
    else high = middle
  }
  const found: Placed[] = []
  for (let index = low; index < placed.length; index += 1) {
    const at = placed[index]
    if (!at || at.top > to) break
    found.push(at)
  }
  return found
}

export function pageAt(placed: readonly Placed[], y: number): Placed | undefined {
  return placed.find((at) => y < at.top + at.height + GAP / 2) ?? placed.at(-1)
}
