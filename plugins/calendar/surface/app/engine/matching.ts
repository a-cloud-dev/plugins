import type { EventFields } from './model'

const BEFORE = 24
const SHOWN = 160

export const plain = (text: string): string => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/ß/g, 'ss')

export const termsOf = (text: string): string[] => plain(text).split(/\s+/).filter(Boolean).slice(0, 8)

const guestsOf = (fields: EventFields) => Object.values(fields.participants).map(({ name, email }) => (name && email && name !== email ? `${name} (${email})` : name || email))

export function isAbout(fields: EventFields, terms: readonly string[]): boolean {
  const told = plain([fields.title, fields.location, fields.description, ...guestsOf(fields)].join('\n'))
  return terms.every((term) => told.includes(term))
}

function around(text: string, term: string): string {
  const letters = [...text]
  let read = ''
  const upTo = plain(text).indexOf(term)
  const at = letters.findIndex((letter) => {
    read += plain(letter)
    return read.length > upTo
  })
  const from = at <= BEFORE ? 0 : at - BEFORE
  const piece = letters.slice(from, from + SHOWN).join('')
  return `${from > 0 ? '…' : ''}${piece.trim()}${from + SHOWN < letters.length ? '…' : ''}`
}

export function reasonOf(fields: EventFields, terms: readonly string[]): string | null {
  const seen = plain(`${fields.title}\n${fields.location}`)
  const term = terms.find((one) => !seen.includes(one))
  if (term === undefined) return null
  const texts = [fields.description.replace(/\s+/g, ' '), ...guestsOf(fields)]
  const found = texts.find((text) => plain(text).includes(term))
  return found === undefined ? null : around(found, term)
}
