import { reading } from '../model/arrange.ts'
import type { Thing } from '../model/thing.ts'

const flat = (text: string): string => text.normalize('NFKD').replace(/\p{M}/gu, '').toLowerCase()

export function found(things: readonly Thing[], words: string): readonly Thing[] {
  const wanted = flat(words).split(/\s+/).filter((word) => word !== '')
  if (wanted.length === 0) return []
  return reading(things.filter(({ text }) => text !== '' && wanted.every((word) => flat(text).includes(word))))
}
