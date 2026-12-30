import type { Frame, Spot } from './types.ts'

export const FARTHEST_IN = 16
const TILE = 256
const BESIDE = 60

const inside = (latitude: number) => Math.min(85, Math.max(-85, latitude))
const upOf = (latitude: number) => Math.log(Math.tan(Math.PI / 4 + (inside(latitude) * Math.PI) / 360)) / (2 * Math.PI)
const latitudeOf = (up: number) => (Math.atan(Math.exp(up * 2 * Math.PI)) * 360) / Math.PI - 90

export function middleOf({ south, west, north, east }: Omit<Frame, 'zoom'>): [number, number] {
  return [latitudeOf((upOf(south) + upOf(north)) / 2), (west + east) / 2]
}

export function fitting(part: Omit<Frame, 'zoom'>, room: { width: number; height: number }): number {
  const across = ((part.east - part.west) / 360) * TILE
  const up = (upOf(part.north) - upOf(part.south)) * TILE
  return Math.floor(Math.log2(Math.min(room.width / across, room.height / up)))
}

export function stepTo(spot: Spot, zoom: number, room: { width: number; height: number }): number | 'open' {
  const isOnePlace = fitting(spot, { width: BESIDE, height: BESIDE }) >= FARTHEST_IN
  if (spot.count === 1 || zoom >= FARTHEST_IN || isOnePlace) return 'open'
  return Math.min(FARTHEST_IN, Math.max(zoom + 1, fitting(spot, room)))
}
