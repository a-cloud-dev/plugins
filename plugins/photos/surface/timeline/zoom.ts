export type View = { scale: number; x: number; y: number }

export const WHOLE: View = { scale: 1, x: 0, y: 0 }
const MOST = 8

type Size = { width: number; height: number }

export function kept(view: View, box: Size): View {
  const scale = Math.min(MOST, Math.max(1, view.scale))
  const [wide, high] = [((scale - 1) * box.width) / 2, ((scale - 1) * box.height) / 2]
  return { scale, x: Math.min(wide, Math.max(-wide, view.x)), y: Math.min(high, Math.max(-high, view.y)) }
}

export function zoomed(view: View, by: number, at: { x: number; y: number }, box: Size): View {
  const scale = Math.min(MOST, Math.max(1, view.scale * by))
  const real = scale / view.scale
  return kept({ scale, x: at.x - (at.x - view.x) * real, y: at.y - (at.y - view.y) * real }, box)
}

export type Swipe = 'before' | 'after' | 'close' | null

export function swipeOf(x: number, y: number): Swipe {
  const [across, down] = [Math.abs(x), Math.abs(y)]
  if (across > 56 && across > down * 1.4) return x > 0 ? 'before' : 'after'
  return y > 90 && down > across * 1.4 ? 'close' : null
}
