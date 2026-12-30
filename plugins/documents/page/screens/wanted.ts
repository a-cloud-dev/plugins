import type { Wanted } from '../generated.ts'
import { trialsOf } from './trials.ts'

type Narrow = Omit<Wanted, 'words' | 'order' | 'part'>

const NARROW: (keyof Narrow)[] = ['sender', 'kind', 'class', 'tag', 'place', 'from', 'to', 'show', 'one', 'own']

export const NOTHING: Wanted = { words: '', sender: null, kind: null, class: null, tag: null, place: null, from: null, to: null, show: null, order: null, part: null, one: null, own: null }

export const queryOf = (wanted: Wanted): Record<string, string> =>
  Object.fromEntries(
    Object.entries(wanted)
      .filter(([name, value]) => value !== null && value !== '' && !(name === 'part' && value === 0))
      .map(([name, value]) => [name, String(value)]),
  )

export const addressOf = (wanted: Wanted): string => {
  const query = Object.entries(queryOf(wanted)).map(([name, value]) => `${name}=${encodeURIComponent(value)}`)
  return query.length > 0 ? `/?${query.join('&')}` : '/'
}

export const usedIn = (wanted: Wanted): number => NARROW.filter((name) => name !== 'own' && wanted[name] !== null).length + trialsOf(wanted.own).length

export const isNarrowed = (wanted: Wanted): boolean => wanted.words.trim() !== '' || usedIn(wanted) > 0

export const isSame = (one: Wanted, other: Wanted): boolean => addressOf({ ...one, part: null }) === addressOf({ ...other, part: null })
