import { generateKeyBetween, generateNKeysBetween } from 'fractional-indexing'
import type { Thing } from './thing.ts'

type Placed = Pick<Thing, 'id' | 'z'>

export function byPlace(first: Placed, second: Placed): number {
  if (first.z !== second.z) return first.z < second.z ? -1 : 1
  return first.id < second.id ? -1 : Number(first.id > second.id)
}

export function isPlace(key: string): boolean {
  try {
    generateKeyBetween(key, null)
    return true
  } catch {
    return false
  }
}

export const places = (count: number): string[] => generateNKeysBetween(null, null, count)

export function above(things: readonly Placed[], count: number): string[] {
  const top = things.reduce<string | null>((most, { z }) => (most === null || z > most ? z : most), null)
  return generateNKeysBetween(top, null, count)
}

export function below(things: readonly Placed[], count: number): string[] {
  const bottom = things.reduce<string | null>((least, { z }) => (least === null || z < least ? z : least), null)
  return generateNKeysBetween(null, bottom, count)
}

export function between(first: string | null, second: string | null, count: number): string[] {
  return generateNKeysBetween(first, first !== null && second !== null && first >= second ? null : second, count)
}

export function shifted(ordered: readonly Placed[], chosen: ReadonlySet<string>, isUp: boolean): Map<string, string> {
  const row = isUp ? ordered : ordered.toReversed()
  const last = row.findLastIndex(({ id }) => chosen.has(id))
  const moving = ordered.filter(({ id }) => chosen.has(id))
  const next = row.slice(last + 1).find(({ z }) => z !== row[last]?.z) ?? null
  if (!next) return new Map()
  const past = row.slice(row.findIndex(({ id }) => id === next.id) + 1).find(({ z }) => z !== next.z) ?? null
  const keys = isUp ? between(next.z, past?.z ?? null, moving.length) : between(past?.z ?? null, next.z, moving.length)
  return new Map(moving.map(({ id }, place) => [id, keys[place] ?? next.z]))
}
