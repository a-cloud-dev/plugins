import { contains, grown, type Point, type Rect } from './geometry.ts'

const MOST_TRIES = 2000

const crosses = (first: Rect, second: Rect): boolean => first.x < second.x + second.w && second.x < first.x + first.w && first.y < second.y + second.h && second.y < first.y + first.h

export function freePlace(box: Rect, taken: readonly Rect[], gap: number, rooms: readonly Rect[] = []): Point {
  const far = ({ x, y }: Point): number => Math.hypot(x - box.x, y - box.y)
  const walls = taken.map((one) => grown(one, gap))
  const open = rooms.map((room) => ({ room, wall: grown(room, gap) }))
  const inTheWay = (spot: Rect): Rect | undefined => walls.find((wall) => crosses(wall, spot)) ?? open.find(({ room, wall }) => crosses(wall, spot) && !contains(room, spot))?.wall
  const waiting: Point[] = [{ x: box.x, y: box.y }]
  const known = new Set([`${box.x} ${box.y}`])
  for (let tries = 0; tries < MOST_TRIES && waiting.length > 0; tries += 1) {
    const nearest = waiting.reduce((best, spot, at) => (far(spot) < far(waiting[best] ?? spot) ? at : best), 0)
    const [spot] = waiting.splice(nearest, 1)
    if (!spot) break
    const wall = inTheWay({ ...box, ...spot })
    if (!wall) return spot
    const { x, y } = spot
    for (const next of [{ x: wall.x + wall.w, y }, { x: wall.x - box.w, y }, { x, y: wall.y + wall.h }, { x, y: wall.y - box.h }]) {
      const name = `${next.x} ${next.y}`
      if (!known.has(name)) waiting.push(next)
      known.add(name)
    }
  }
  return { x: [...walls, ...open.map(({ wall }) => wall)].reduce((right, wall) => Math.max(right, wall.x + wall.w), box.x), y: box.y }
}
