import type { Conditions } from './types.ts'

export type Asked = Conditions & { after: string; before: string; place: string }

export const NOTHING: Conditions = { from: '', to: '', subject: '', words: '', without: '', files: false, larger: null }

const group = (name: string, value: string): string[] => {
  const text = value.trim()
  if (text === '') return []
  return [`${name}:${/^[^\s(){}]+$/.test(text) ? text : `(${text})`}`]
}

export function queryOf(asked: Asked): string {
  const parts = [
    ...group('from', asked.from),
    ...group('to', asked.to),
    ...group('subject', asked.subject),
    ...(asked.words.trim() === '' ? [] : [asked.words.trim()]),
    ...(asked.without.trim() === '' ? [] : [`-{${asked.without.trim()}}`]),
    ...(asked.files ? ['has:attachment'] : []),
    ...(asked.larger ? [`larger:${asked.larger}m`] : []),
    ...(asked.after === '' ? [] : [`after:${asked.after}`]),
    ...(asked.before === '' ? [] : [`before:${asked.before}`]),
    ...(asked.place === '' ? [] : [`in:${asked.place}`]),
  ]
  return parts.join(' ')
}

const termsOf = (query: string): string[] => query.split(/\s+/).filter(Boolean)

export const hasTerm = (query: string, term: string): boolean => termsOf(query).includes(term)

export function toggled(query: string, term: string): string {
  if (!hasTerm(query, term)) return `${query.trim()} ${term}`.trim()
  return query.trim().split(/(\s+)/).filter((part) => part !== term).join('').trim()
}
