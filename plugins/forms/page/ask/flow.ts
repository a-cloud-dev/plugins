import type { Item, Kind } from '../shared/types.ts'
import { OTHER, type Place, type Value, type Values } from './value.ts'

export type Part = { section: Item | null; items: Item[] }
export const END = 'end'

export function partsOf(items: Item[]): Part[] {
  const parts: Part[] = [{ section: null, items: [] }]
  for (const item of items) {
    if (item.kind === 'section') parts.push({ section: item, items: [] })
    else parts.at(-1)?.items.push(item)
  }
  return parts.length > 1 && parts[0]?.items.length === 0 ? parts.slice(1) : parts
}

export function isMet(value: Value | undefined, any: string[]): boolean {
  if (!value) return false
  const { picks = [], other = null, number } = value
  return picks.some((pick) => any.includes(pick)) || (other !== null && any.includes(OTHER)) || (number !== undefined && any.includes(String(number)))
}

function shownOf(items: Item[], part: Part, seen: Set<string>, values: Values): Item[] {
  const known = new Set(items.map(({ id }) => id))
  const shown: Item[] = []
  for (const item of part.items) {
    const { when } = item
    const isShown = when.item === '' || !known.has(when.item) || (seen.has(when.item) && isMet(values[when.item], when.any))
    if (!isShown) continue
    seen.add(item.id)
    shown.push(item)
  }
  return shown
}

function goalOf(part: Part, shown: Item[], values: Values): string {
  const goals = shown.flatMap(({ id, kind, options }) => (kind === 'one' || kind === 'drop' ? options.filter((option) => option.goto !== '' && values[id]?.picks?.includes(option.id)).map((option) => option.goto) : []))
  return goals.at(-1) ?? part.section?.next ?? ''
}

export function walk(items: Item[], values: Values): Part[] {
  const parts = partsOf(items)
  const seen = new Set<string>()
  const walked: Part[] = []
  let at = 0
  while (at < parts.length) {
    const part = parts[at]
    if (!part) break
    const shown = shownOf(items, part, seen, values)
    walked.push({ section: part.section, items: shown })
    const goal = goalOf(part, shown, values)
    if (goal === END) break
    const there = parts.findIndex(({ section }) => section !== null && section.id === goal)
    at = there > at ? there : at + 1
  }
  return walked
}

const placeOf = ({ street, postcode, city, country }: Place): string => [street, `${postcode} ${city}`.trim(), country].filter((part) => part !== '').join(', ')

export function spoken(item: Item, value: Value = {}): string {
  const wordsOf = (id: string) => item.options.find((option) => option.id === id)?.text ?? ''
  if (value.lines) return item.rows.flatMap(({ id, text }) => (value.lines?.[id]?.length ? `${text}: ${value.lines[id].map(wordsOf).join(', ')}` : [])).join('; ')
  if (value.place) return placeOf(value.place)
  if (value.files) return value.files.map(({ name }) => name).join(', ')
  if (value.picks || typeof value.other === 'string') return [...(value.picks ?? []).map(wordsOf), ...(value.other ? [value.other] : [])].join(', ')
  return value.number === undefined ? (value.text?.trim() ?? '') : String(value.number)
}

export const HOLE = /\{\{([a-z0-9]{1,12})\}\}/g

export function filledIn(text: string, items: Item[], values: Values, wordsOf = (_: Kind, words: string) => words): string {
  if (!text.includes('{{')) return text
  const seen = new Set(walk(items, values).flatMap((part) => part.items.map(({ id }) => id)))
  return text.replace(HOLE, (_, id: string) => {
    const item = items.find((one) => one.id === id)
    return item && seen.has(id) ? wordsOf(item.kind, spoken(item, values[id])) : ''
  })
}
