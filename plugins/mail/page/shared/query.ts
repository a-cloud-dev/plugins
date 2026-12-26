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

const TERM = /[^\s:"(){}]+:(?:"[^"]*"|\([^)]*\)|\{[^}]*\}|[^\s"(){}]*)|"[^"]*"|\([^)]*\)|\{[^}]*\}|\S+/g

const termsOf = (query: string): string[] => query.match(TERM) ?? []
const isFor = (names: string[]) => (term: string) => names.some((name) => term.toLowerCase().startsWith(`${name}:`))

export const hasTerm = (query: string, term: string): boolean => termsOf(query).includes(term)

export function toggled(query: string, term: string): string {
  const terms = termsOf(query)
  return (terms.includes(term) ? terms.filter((one) => one !== term) : [...terms, term]).join(' ')
}

export function valueOf(query: string, names: string[]): string {
  const found = termsOf(query).find(isFor(names)) ?? ''
  return found.slice(found.indexOf(':') + 1).replace(/^["(]|[")]$/g, '')
}

export function replaced(query: string, names: string[], value: string): string {
  const [name = ''] = names
  const rest = termsOf(query).filter((term) => !isFor(names)(term))
  const plain = value.replace(/["(){}]/g, ' ').trim()
  return (plain === '' ? rest : [...rest, `${name}:${/\s/.test(plain) ? `"${plain}"` : plain}`]).join(' ')
}
