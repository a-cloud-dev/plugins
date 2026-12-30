import type { Item } from '../shared/types.ts'
import { isEmpty, OTHER, type Value, type Values } from './value.ts'

const plain = (text: string): string => text.trim().toLowerCase()

function picked(item: Item, text: string): Value {
  const find = (word: string) => item.options.find(({ id, text: own }) => id === word.trim() || plain(own) === plain(word))?.id
  const whole = find(text)
  if (whole !== undefined) return { picks: [whole] }
  if (item.kind === 'many') {
    const picks = text.split(',').flatMap((word) => find(word) ?? [])
    if (picks.length > 0) return { picks: [...new Set(picks)] }
  }
  return item.other && text.trim() !== '' && text !== OTHER ? { other: text.trim() } : {}
}

function valueOf(item: Item, text: string): Value {
  switch (item.kind) {
    case 'one':
    case 'many':
    case 'drop':
      return picked(item, text)
    case 'scale':
    case 'stars': {
      const number = Number(text)
      const low = item.kind === 'stars' ? 1 : item.low
      return Number.isInteger(number) && text.trim() !== '' && number >= low && number <= item.high ? { number } : {}
    }
    case 'short':
    case 'long':
    case 'number':
    case 'date':
    case 'time':
      return { text }
    default:
      return {}
  }
}

export function prefilled(items: Item[], given: Record<string, string>): Values {
  const filled = items.map((item): [string, Value] => [item.id, valueOf(item, given[item.id] ?? '')])
  return Object.fromEntries(filled.filter(([id, value]) => given[id] !== undefined && !isEmpty(value)))
}

function wordsOf({ text, picks = [], other, number }: Value): string {
  if (picks.length > 0) return picks.join(',')
  if (typeof other === 'string') return other
  return number === undefined ? (text?.trim() ?? '') : String(number)
}

export function linkOf(form: number, items: Item[], values: Values): string {
  const known = items.flatMap(({ id }) => {
    const words = values[id] ? wordsOf(values[id]) : ''
    return words === '' ? [] : [`${id}=${encodeURIComponent(words)}`]
  })
  return known.length === 0 ? `/f/${form}` : `/f/${form}?${known.join('&')}`
}
