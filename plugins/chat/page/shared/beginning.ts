import type { People, Talk } from '../generated.ts'

export type Look = 'known' | 'asking' | 'failed'

export type Begins = { people: string[]; names: string[]; name: string; look: Look; tries: number; words: string; sealed: boolean }

const kept = new Map<'words', string>()

export const waiting = (): string => kept.get('words') ?? ''

export const keepWaiting = (words: string): void => void kept.set('words', words.trim())

export const lookOf = (isKnown: boolean, isFailed: boolean): Look => (isKnown ? 'known' : isFailed ? 'failed' : 'asking')

type Named = { id: string }

export const peoplePath = (people: readonly Named[]): string => (people.length === 0 ? '/people' : `/people?with=${people.map((person) => encodeURIComponent(person.id)).join(',')}`)

const isSame = (some: readonly Named[], others: readonly Named[]): boolean => some.length === others.length && some.every((one) => others.some((other) => other.id === one.id))

export function metIn({ frame, to, met }: Pick<People, 'frame' | 'to' | 'met'>, people: readonly Named[], name: string): { isKnown: boolean; talk: Talk | null } {
  const isKnown = isSame(to, people)
  if (!isKnown || met === null || (people.length > 1 && name.trim() !== '')) return { isKnown, talk: null }
  const talk: Talk = {
    ...met, frame, newer: null, at: null, panel: null, find: null, resting: false, list: null, notices: [], thread: null, pins: [], seen: [], typing: [], answers: [], files: null, call: null, meeting: null, planned_by_me: false,
  }
  return { isKnown, talk }
}
