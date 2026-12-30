import type { GeoJSON, Position } from 'geojson'
import { feature, mesh } from 'topojson-client'
import type { GeometryCollection, Topology } from 'topojson-specification'
import geojsonvt from 'geojson-vt'
import { unrolled } from './unrolled.ts'

export type World = Topology<{ countries: GeometryCollection<{ name: string }>; land: GeometryCollection }>
export type Ring = readonly (readonly [number, number])[]
export type Part = { land: Ring[]; borders: Ring[] }
export type Country = { code: string; name: string; latitude: number; longitude: number; width: number }

const EXTENT = 4096
const SLICED = { maxZoom: 18, indexMaxZoom: 4, indexMaxPoints: 50_000, tolerance: 3, extent: EXTENT, buffer: 64 }

export type Slices = (zoom: number, across: number, down: number) => Part

export function slicing(world: World): Slices {
  const ground: GeoJSON = { type: 'FeatureCollection', features: feature(world, world.objects.land).features.map((one) => ({ ...one, geometry: unrolled(one.geometry) })) }
  const land = geojsonvt(ground, SLICED)
  const borders = geojsonvt(unrolled(mesh(world, world.objects.countries, (one, other) => one !== other)), SLICED)
  const ringsOf = (from: typeof land, at: [number, number, number]): Ring[] => {
    const rings: Ring[] = []
    for (const part of from.getTile(...at)?.features ?? []) if (part.type !== 1) rings.push(...part.geometry)
    return rings
  }
  return (zoom, across, down) => ({ land: ringsOf(land, [zoom, across, down]), borders: ringsOf(borders, [zoom, across, down]) })
}

export function draw(context: CanvasRenderingContext2D, side: number, { land, borders }: Part, colours: { land: string; coast: string; border: string }): void {
  const scale = side / EXTENT
  const pathOf = (rings: readonly Ring[]) => {
    const path = new Path2D()
    for (const ring of rings) ring.forEach(([x, y], at) => (at === 0 ? path.moveTo(x * scale, y * scale) : path.lineTo(x * scale, y * scale)))
    return path
  }
  const ground = pathOf(land)
  context.fillStyle = colours.land
  context.fill(ground, 'evenodd')
  context.lineWidth = side / 256
  context.strokeStyle = colours.coast
  context.stroke(ground)
  context.strokeStyle = colours.border
  context.stroke(pathOf(borders))
}

function middleOf(ring: readonly Position[]): { area: number; across: number; up: number } {
  let [area, across, up] = [0, 0, 0]
  ring.forEach(([x = 0, y = 0], at) => {
    const [nextX = 0, nextY = 0] = ring[(at + 1) % ring.length] ?? []
    const part = x * nextY - nextX * y
    area += part
    across += (x + nextX) * part
    up += (y + nextY) * part
  })
  return area === 0 ? { area, across: 0, up: 0 } : { area: Math.abs(area) / 2, across: across / (3 * area), up: up / (3 * area) }
}

export function countriesOf(world: World): Country[] {
  return feature(world, world.objects.countries).features.flatMap(({ id, properties, geometry: rolled }) => {
    const geometry = unrolled(rolled)
    const shapes = geometry.type === 'Polygon' ? [geometry.coordinates] : geometry.type === 'MultiPolygon' ? geometry.coordinates : []
    const outer = shapes.flatMap(([ring]) => (ring ? [{ ring, ...middleOf(ring) }] : []))
    const [largest] = outer.sort((one, other) => other.area - one.area)
    if (!largest) return []
    const all = largest.ring.map(([x = 0]) => x)
    const width = all.reduce((most, x) => Math.max(most, x), -540) - all.reduce((least, x) => Math.min(least, x), 540)
    return [{ code: String(id ?? ''), name: properties.name, latitude: largest.up, longitude: largest.across, width }]
  })
}

export function naming(locale: string): (country: Country) => string {
  const names = new Intl.DisplayNames(locale, { type: 'region', fallback: 'none' })
  return ({ code, name }) => {
    try {
      const { region } = new Intl.Locale(`und-${code}`)
      return (region && names.of(region)) || name
    } catch {
      return name
    }
  }
}
