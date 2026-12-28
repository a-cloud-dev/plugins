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

const TERM = /[^\s:"(){}]+:(?:"[^"]*"|\([^)]*\)|\{[^}]*\}|[^\s"(){}]*)|-?"[^"]*"|-?\([^)]*\)|-?\{[^}]*\}|\S+/g

const termsOf = (query: string): string[] => query.match(TERM) ?? []
const isFor = (names: string[]) => (term: string) => names.some((name) => term.toLowerCase().startsWith(`${name}:`))

const EMPTY: Asked = { ...NOTHING, after: '', before: '', place: '' }
const DAY = /^\d{4}-\d\d-\d\d$/
export const PLACES = ['anywhere', 'inbox', 'sent', 'spam', 'trash']
export const SIZES = [1, 5, 10, 20]
const TOLD: Record<string, 'from' | 'to' | 'subject'> = { from: 'from', von: 'from', to: 'to', an: 'to', subject: 'subject', betreff: 'subject' }

function fieldOf(term: string, held: Asked): Partial<Asked> | null {
  const colon = term.indexOf(':')
  const name = term.slice(0, colon).toLowerCase()
  const value = term.slice(colon + 1)
  if (/^-(?:"|[^\s:({]+$)/.test(term)) return { without: `${held.without} ${term.slice(1)}`.trim() }
  if (term.startsWith('-{')) return { without: `${held.without} ${term.slice(2, -1)}`.trim() }
  if (colon < 1 || value === '') return null
  const told = TOLD[name]
  if (told) return held[told] === '' ? { [told]: value.replace(/^\((.*)\)$/, '$1') } : null
  if (term.toLowerCase() === 'has:attachment') return { files: true }
  if (name === 'larger') return held.larger === null && SIZES.some((size) => `${size}m` === value) ? { larger: parseInt(value, 10) } : null
  if (name === 'after' || name === 'before') return held[name] === '' && DAY.test(value) ? { [name]: value } : null
  return name === 'in' && held.place === '' && PLACES.includes(value) ? { place: value } : null
}

const isPlain = (query: string): boolean => {
  const bare = query.replace(/"[^"]*"/g, '')
  const isNested = /[({][^)}]*[({]/.test(bare)
  return !bare.includes('"') && !isNested && bare.split(/[({]/).length === bare.split(/[)}]/).length && !/(^|\s)OR(\s|$)/.test(bare)
}

export function askedOf(query: string): Asked {
  if (!isPlain(query)) return { ...EMPTY, words: query.trim() }
  return termsOf(query).reduce<Asked>((held, term) => ({ ...held, ...(fieldOf(term, held) ?? { words: `${held.words} ${term}`.trim() }) }), EMPTY)
}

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
