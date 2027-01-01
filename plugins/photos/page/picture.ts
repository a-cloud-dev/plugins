import type { Json } from '@a-cloud/ui'
import type { Lens } from './generated.ts'

export type Picture = {
  id: number
  file: string
  name: string
  size: number
  taken: number
  width: number
  height: number
  seconds: number
  camera: string
  lens: string
  exposure: string
  latitude?: number | null
  longitude?: number | null
  place: string
  place_de: string
  readable: boolean
  mapped: boolean
}

type Fields = Readonly<Record<string, unknown>>

export const fieldsOf = (data: unknown): Fields => (typeof data === 'object' && data !== null ? { ...data } : {})
const isPicture = (data: unknown): data is Picture => 'file' in fieldsOf(data) && 'readable' in fieldsOf(data)

export const pictureOf = (data: unknown): Picture | null => (isPicture(data) ? data : null)

export const idsOf = (data: unknown): number[] => (Array.isArray(data) ? data.map(Number) : [])

type Where = { lens: Lens; album: number | null; someone: number | null; folder: number | null; query: string }

export function sightOf(data: Json, { lens, album, someone, folder, query }: Where, w: string): Where & { start: number; most: number; whole: number[]; w: string } {
  const { start, most, whole } = fieldsOf(data)
  return { start: Number(start), most: Number(most), lens, album, someone, folder, query, whole: idsOf(whole), w }
}

export function spanOf(data: Json, { lens, album, someone, folder, query }: Where): Where & { from: number; to: number } {
  const { from, to } = fieldsOf(data)
  return { from: Number(from), to: Number(to), lens, album, someone, folder, query }
}
