declare module 'geojson-vt' {
  import type { GeoJSON } from 'geojson'
  type Point = [number, number]
  export type Piece = { type: 1; geometry: Point[] } | { type: 2 | 3; geometry: Point[][] }
  export type Index = { getTile: (zoom: number, across: number, down: number) => { features: Piece[] } | null }
  export type Wishes = { maxZoom?: number; indexMaxZoom?: number; indexMaxPoints?: number; tolerance?: number; extent?: number; buffer?: number }
  export default function geojsonvt(data: GeoJSON, wishes?: Wishes): Index
}
