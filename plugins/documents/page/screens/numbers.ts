import type { Numbers } from '../generated.ts'

export const PLACES: Readonly<Record<string, number>> = { small: 189, middle: 65, large: 24 }
export const FORMATS = ['small', 'middle', 'large'] as const
export const MOST_SHEETS = 10
export const MOST = 999_999_999

const DIGITS = 5

export type Order = { format: string; first: string; sheets: string; place: string }

export const written = (prefix: string, number: number): string => `${prefix}${String(number).padStart(DIGITS, '0')}`

export const startOf = ({ last, printed }: Numbers): Order => ({ format: 'small', first: String(Math.max(last, printed) + 1), sheets: '1', place: '1' })

const whole = (text: string, most: number): number | null => {
  const number = /^\d{1,9}$/.test(text.trim()) ? Number(text) : 0
  return number >= 1 && number <= most ? number : null
}

export function checked({ format, first, sheets, place }: Order) {
  const places = PLACES[format] ?? 1
  const found = { first: whole(first, MOST), sheets: whole(sheets, MOST_SHEETS), place: whole(place, places) }
  const count = found.sheets && found.place ? found.sheets * places - found.place + 1 : 0
  const last = (found.first ?? 1) + count - 1
  return { ...found, first: last > MOST ? null : found.first, last, places }
}

export function sheetsOf(prefix: string, order: Order): string[][] {
  const { first, sheets, place, places } = checked(order)
  if (first === null || sheets === null || place === null) return []
  return Array.from({ length: sheets }, (_, at) => {
    const from = at === 0 ? 0 : at * places - place + 1
    const count = at === 0 ? places - place + 1 : places
    return Array.from({ length: count }, (__, n) => written(prefix, first + from + n))
  })
}
