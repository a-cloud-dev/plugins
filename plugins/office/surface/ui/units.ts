import type { Words } from '../core/words.ts'

export type Unit = 'pt' | 'length' | 'plain' | 'percent' | 'lines' | 'seconds'

const POINTS_PER_CM = 72 / 2.54

const WORDS: Record<Unit, Words> = { pt: ['pt', 'pt'], length: ['cm', 'cm'], plain: ['', ''], percent: ['%', '%'], lines: ['lines', 'Zeilen'], seconds: ['s', 's'] }

export const unitWords = (unit: Unit): Words => WORDS[unit]

const german = (): boolean => typeof document !== 'undefined' && document.documentElement.lang.startsWith('de')

export const toRead = (value: unknown): string => (typeof value === 'number' ? value.toLocaleString(german() ? 'de' : 'en') : String(value ?? ''))

export function toShown(value: number, unit: Unit): string {
  const shown = unit === 'length' ? value / POINTS_PER_CM : value
  const text = String(Math.round(shown * 100) / 100)
  return german() ? text.replace('.', ',') : text
}

export function fromShown(text: string, unit: Unit): number | null {
  const match = /^\s*(-?\d*[.,]?\d+)\s*(cm|mm|in|"|pt|%)?\s*$/.exec(text)
  if (!match?.[1]) return null
  const value = Number(match[1].replace(',', '.'))
  if (unit !== 'length' && unit !== 'pt') return value
  const given = match[2] ?? (unit === 'length' ? 'cm' : 'pt')
  const factor = { cm: POINTS_PER_CM, mm: POINTS_PER_CM / 10, in: 72, '"': 72, pt: 1, '%': 1 }[given] ?? 1
  return Math.round(value * factor * 1000) / 1000
}
