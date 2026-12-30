import type { Wanted } from '../generated.ts'

type Narrow = Omit<Wanted, 'words' | 'order' | 'part'>

const NARROW: (keyof Narrow)[] = ['sender', 'kind', 'class', 'tag', 'place', 'from', 'to', 'show', 'one', 'field']

export const NOTHING: Wanted = { words: '', sender: null, kind: null, class: null, tag: null, place: null, from: null, to: null, show: null, order: null, part: null, one: null, field: null, holds: null, least: null, most: null }

export const queryOf = (wanted: Wanted): Record<string, string> =>
  Object.fromEntries(
    Object.entries(wanted)
      .filter(([, value]) => value !== null && value !== '' && value !== 0)
      .map(([name, value]) => [name, String(value)]),
  )

export const addressOf = (wanted: Wanted): string => {
  const query = Object.entries(queryOf(wanted)).map(([name, value]) => `${name}=${encodeURIComponent(value)}`)
  return query.length > 0 ? `/?${query.join('&')}` : '/'
}

export const usedIn = (wanted: Wanted): number => NARROW.filter((name) => wanted[name] !== null).length

export const isNarrowed = (wanted: Wanted): boolean => wanted.words.trim() !== '' || usedIn(wanted) > 0

export const isSame = (one: Wanted, other: Wanted): boolean => addressOf({ ...one, part: null }) === addressOf({ ...other, part: null })
