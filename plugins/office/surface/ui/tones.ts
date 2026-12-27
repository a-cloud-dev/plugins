import type { CSSProperties } from 'react'

const TONES = ['#4f56b8', '#a8410f', '#7b3fa8', '#a02a63', '#1b6a99', '#7a5a00']

function first(id: string): number {
  let hash = 0
  for (const letter of id) hash = (hash * 31 + (letter.codePointAt(0) ?? 0)) >>> 0
  return hash % TONES.length
}

export function tonesOf(ids: readonly string[]): ReadonlyMap<string, string> {
  const taken = new Map<string, string>()
  for (const id of ids) {
    const wished = first(id)
    const turned = [...TONES.slice(wished), ...TONES.slice(0, wished)]
    const used = new Set(taken.values())
    taken.set(id, turned.find((tone) => !used.has(tone)) ?? turned[0] ?? '#4f56b8')
  }
  return taken
}

export const toned = (tone: string): CSSProperties => ({ '--tone': tone }) as CSSProperties
