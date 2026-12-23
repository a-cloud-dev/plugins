import type { Contact } from './types.ts'

const SHAPE = /^[^\s@<>,;"]+@[^\s@<>,;"]+$/

export const isAddress = (text: string): boolean => SHAPE.test(text)

export function written(one: Contact): string {
  if (one.name === '' || one.name === one.address) return one.address
  return /[,;"<>@]/.test(one.name) ? `"${one.name.replaceAll('"', '')}" <${one.address}>` : `${one.name} <${one.address}>`
}

function parts(text: string): string[] {
  const found: string[] = []
  let part = ''
  let quoted = false
  for (const letter of text) {
    if (letter === '"') quoted = !quoted
    const ends = letter === ';' || letter === '\n' || (letter === ',' && (part.includes('@') || part.trim() === ''))
    if (!quoted && ends) {
      found.push(part)
      part = ''
    } else part += letter
  }
  return [...found, part]
}

function read(part: string): Contact | null {
  const text = part.trim()
  if (text === '') return null
  const named = /^(.*)<([^<>]*)>$/.exec(text)
  if (!named) return { name: '', address: text }
  return { name: (named[1] ?? '').trim().replace(/^"(.*)"$/, '$1'), address: (named[2] ?? '').trim() }
}

export const readAll = (text: string): Contact[] => parts(text).flatMap((part) => read(part) ?? [])

export const lastPart = (text: string): string => (parts(text).at(-1) ?? '').trim()

export function completed(text: string, one: Contact): string {
  const kept = parts(text).slice(0, -1).flatMap((part) => read(part) ?? [])
  return [...kept, one].map((held) => `${written(held)}, `).join('')
}

export const shownAll = (people: Contact[]): string => people.map((one) => `${written(one)}, `).join('')

export const nameOf = (one: Contact): string => one.name || one.address

export const same = (one: Contact, other: Contact): boolean => one.address.toLowerCase() === other.address.toLowerCase()

export function once(people: Contact[], without: Contact[] = []): Contact[] {
  return people.filter((one, at) => one.address !== '' && !without.some((other) => same(one, other)) && people.findIndex((other) => same(one, other)) === at)
}
