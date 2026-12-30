import { useFormat, useLocale } from '@a-cloud/ui'
import type { Item } from '../shared/types.ts'
import { numberOf, wrongWith, type Value, type Values } from './value.ts'

export const canonical = (item: Item, value: Value, locale: string): Value => (item.kind === 'number' && value.text !== undefined ? { ...value, text: numberOf(value.text, locale) } : value)

export const canonicalAll = (items: Item[], values: Values, locale: string): Values =>
  Object.fromEntries(items.flatMap((item) => (values[item.id] ? [[item.id, canonical(item, values[item.id] ?? {}, locale)]] : [])))

export function useWrong(): (items: Item[], values: Values) => Record<string, string> {
  const { fill, when } = useFormat()
  const locale = useLocale()
  const wordsFor = (item: Item, value: Value): string | null => {
    const wrong = wrongWith(item, canonical(item, value, locale))
    if (wrong === null) return null
    const { low, high, mask, words } = item.check
    if (words !== '' && wrong !== 'needed' && wrong !== 'needed.rows') return words
    const shown = (bound: string) => (item.kind === 'date' && bound !== '' ? when(bound, 'date') : bound)
    return fill(`wrong.${wrong}`, { low: shown(low), high: shown(high), mask })
  }
  return (items, values) =>
    Object.fromEntries(
      items.flatMap((item) => {
        const words = wordsFor(item, values[item.id] ?? {})
        return words === null ? [] : [[item.id, words]]
      }),
    )
}
