import { createContext, use } from 'react'

export type Words = readonly [english: string, german: string]
export type Speak = (words: Words) => string

const english: Speak = (words) => words[0]
const german: Speak = (words) => words[1]

export const speakerOf = (locale: string): Speak => (locale.startsWith('de') ? german : english)

export const LocaleContext = createContext('en')

export function useWords(): Speak {
  return speakerOf(use(LocaleContext))
}

export const APPLE = typeof navigator !== 'undefined' && /mac|iphone|ipad/i.test(navigator.userAgent)

const GERMAN_KEYS: Record<string, string> = { Mod: 'Strg', Shift: 'Umschalt', Delete: 'Entf', Enter: 'Eingabe', PageUp: 'Bild auf', PageDown: 'Bild ab', Home: 'Pos1', End: 'Ende' }
const APPLE_KEYS: Record<string, string> = { Mod: '⌘', Shift: '⇧', Alt: '⌥', Enter: '↩', Delete: '⌦' }

export function shownKeys(shortcut: string, locale: string): string {
  const parts = shortcut.split(' / ')[0]?.split('+') ?? []
  if (APPLE) return parts.map((part) => APPLE_KEYS[part] ?? part).join('')
  const names = locale.startsWith('de') ? GERMAN_KEYS : { Mod: 'Ctrl' }
  return parts.map((part) => (names as Record<string, string>)[part] ?? part).join('+')
}

export const isApple = (): boolean => APPLE
