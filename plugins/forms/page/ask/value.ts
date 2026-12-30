import { hasOptions, type Item } from '../shared/types.ts'

export type Place = { street: string; postcode: string; city: string; country: string }
export type Sent = { id: string; name: string; size: number }
export type Value = { text?: string; picks?: string[]; other?: string | null; lines?: Record<string, string[]>; number?: number; place?: Place; files?: Sent[] }
export type Values = Record<string, Value>
export type Wrong = 'needed' | 'needed.rows' | 'long' | 'number' | 'whole' | 'low' | 'high' | 'letters.low' | 'letters.high' | 'count.low' | 'count.high' | 'day.low' | 'day.high' | 'mail' | 'link' | 'phone' | 'digits' | 'letters' | 'has' | 'mask' | 'place'

export const OTHER = 'other'
export const NOWHERE: Place = { street: '', postcode: '', city: '', country: '' }
const MOST = { short: 500, long: 10_000 }

const LIKES: Record<string, RegExp> = {
  mail: /^[^\s@]+@[^\s@.]+(\.[^\s@.]+)+$/,
  link: /^(https?:\/\/)?[^\s./]+(\.[^\s./]+)+(\/\S*)?$/i,
  phone: /^\+?(?=(\D*\d){5})[\d\s()/.-]+$/,
  digits: /^\d+$/,
  letters: /^[\p{L}\s'-]+$/u,
}

const lettersOf = (text: string): number => [...text].length

export function isEmpty({ text = '', picks = [], other = null, lines = {}, number, place, files = [] }: Value): boolean {
  if (text.trim() !== '' || picks.length > 0 || other !== null || number !== undefined || files.length > 0) return false
  return Object.values(lines).every((columns) => columns.length === 0) && Object.values(place ?? {}).every((part) => part.trim() === '')
}

export const isLikeMask = (text: string, mask: string): boolean =>
  lettersOf(text) === lettersOf(mask) && [...mask].every((sign, at) => (sign === '9' ? /\d/.test([...text][at] ?? '') : sign === 'A' ? /\p{L}/u.test([...text][at] ?? '') : sign === [...text][at]))

export function numberOf(text: string, locale: string): string {
  const [thousands, comma] = locale.startsWith('de') ? ['.', ','] : [',', '.']
  const plain = text.trim().replaceAll(' ', '')
  const [whole = '', part] = plain.split(comma)
  const isGrouped = new RegExp(`^-?\\d{1,3}(\\${thousands}\\d{3})+$`).test(whole)
  const joined = isGrouped ? whole.replaceAll(thousands, '') : whole
  return part === undefined ? joined : `${joined}.${part}`
}

const isNumber = (text: string): boolean => /^-?\d{1,15}(\.\d{1,10})?$/.test(text)

function outside(size: number, { check }: Item): 'low' | 'high' | null {
  if (check.low !== '' && size < Number(check.low)) return 'low'
  return check.high !== '' && size > Number(check.high) ? 'high' : null
}

function wrongText(item: Item, text: string): Wrong | null {
  const { like, mask } = item.check
  if (lettersOf(text) > (item.kind === 'short' ? MOST.short : MOST.long)) return 'long'
  const range = outside(lettersOf(text), item)
  if (range !== null) return `letters.${range}`
  if (like === 'has') return text.toLowerCase().includes(mask.toLowerCase()) ? null : 'has'
  if (like === 'mask') return isLikeMask(text, mask) ? null : 'mask'
  if (like === 'mail' || like === 'link' || like === 'phone' || like === 'digits' || like === 'letters') return LIKES[like]?.test(text) ? null : like
  return null
}

function wrongNumber(item: Item, text: string): Wrong | null {
  if (!isNumber(text)) return 'number'
  if (item.check.whole && !Number.isInteger(Number(text))) return 'whole'
  return outside(Number(text), item)
}

function wrongDay({ check }: Item, text: string): Wrong | null {
  if (check.low !== '' && text < check.low) return 'day.low'
  return check.high !== '' && text > check.high ? 'day.high' : null
}

const hasChoice = ({ kind, options, rows, other }: Item): boolean => (kind === 'grid' ? options.length > 0 && rows.length > 0 : !hasOptions(kind) || other || options.length > 0)

const isUnfinished = (item: Item, value: Value): boolean => item.needed && hasChoice(item) && item.kind === 'grid' && item.rows.some(({ id }) => (value.lines?.[id] ?? []).length === 0)

export function wrongWith(item: Item, value: Value = {}): Wrong | null {
  if (isEmpty(value)) return item.needed && hasChoice(item) ? 'needed' : null
  if (isUnfinished(item, value)) return 'needed.rows'
  const text = value.text?.trim() ?? ''
  switch (item.kind) {
    case 'short':
    case 'long':
      return wrongText(item, text)
    case 'number':
      return wrongNumber(item, text)
    case 'date':
    case 'time':
      return wrongDay(item, text)
    case 'many': {
      const range = outside((value.picks?.length ?? 0) + (typeof value.other === 'string' ? 1 : 0), item)
      return range === null ? null : `count.${range}`
    }
    case 'address':
      return value.place && [value.place.street, value.place.postcode, value.place.city].some((part) => part.trim() === '') ? 'place' : null
    default:
      return null
  }
}
