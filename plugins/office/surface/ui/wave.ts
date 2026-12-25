type Point = readonly [number, number]

const STEP = 2.2

export function wave([x0, y0]: Point, [x1, y1]: Point): string {
  const length = Math.hypot(x1 - x0, y1 - y0)
  if (length < STEP) return ''
  const [along, across] = [(x1 - x0) / length, (y1 - y0) / length]
  const points = Array.from({ length: Math.floor(length / STEP) + 1 }, (_, index) => {
    const [far, high] = [index * STEP, index % 2 ? STEP : 0]
    return `${(x0 + along * far + across * high).toFixed(1)} ${(y0 + across * far - along * high).toFixed(1)}`
  })
  return `M${points.join('L')}`
}
