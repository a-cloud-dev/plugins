export const CM_PX = 96 / 2.54
export const SUBDIVISIONS = 8

export type RulerTick = { offset: number; length: number; label: number | null }

export function rulerTicks(from: number, to: number, zero: number, pxPerCm: number): RulerTick[] {
  const step = pxPerCm / SUBDIVISIONS
  const first = Math.ceil((from - zero) / step)
  const last = Math.floor((to - zero) / step)
  const ticks: RulerTick[] = []
  for (let index = first; index <= last; index += 1) {
    const offset = zero + index * step
    if (index % SUBDIVISIONS === 0) ticks.push({ offset, length: 6, label: Math.abs(index / SUBDIVISIONS) })
    else if (index % (SUBDIVISIONS / 2) === 0) ticks.push({ offset, length: 4, label: null })
    else ticks.push({ offset, length: 2, label: null })
  }
  return ticks
}

export const BASELINE_GAP = 3

export function tickPath(ticks: readonly RulerTick[], thickness: number): string {
  return ticks
    .map((tick) => `M${tick.offset.toFixed(2)} ${thickness - BASELINE_GAP - tick.length}v${tick.length}`)
    .join('')
}
