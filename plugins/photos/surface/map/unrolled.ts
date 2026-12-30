import type { Geometry, Position } from 'geojson'

const HALF = 180

export function line(points: readonly Position[]): Position[] {
  let turn = 0
  let before = points[0]?.[0] ?? 0
  return points.map(([x = 0, y = 0]) => {
    if (x - before > HALF) turn -= 2 * HALF
    if (before - x > HALF) turn += 2 * HALF
    before = x
    return [x + turn, y]
  })
}

function ring(points: readonly Position[]): Position[] {
  const whole = line(points)
  const [first, last] = [whole[0], whole.at(-1)]
  if (!first || !last) return whole
  const [start = 0, up = 0] = first
  const [end = 0] = last
  if (Math.abs(end - start) < HALF) return whole
  const pole = up < 0 ? -90 : 90
  return [...whole, [end, pole], [start, pole], first]
}

export function unrolled(shape: Geometry): Geometry {
  if (shape.type === 'Polygon') return { type: 'Polygon', coordinates: shape.coordinates.map(ring) }
  if (shape.type === 'MultiPolygon') return { type: 'MultiPolygon', coordinates: shape.coordinates.map((part) => part.map(ring)) }
  if (shape.type === 'MultiLineString') return { type: 'MultiLineString', coordinates: shape.coordinates.map(line) }
  return shape
}
