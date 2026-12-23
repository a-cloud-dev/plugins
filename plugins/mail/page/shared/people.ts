import type { Contact } from './types.ts'

const SHAPE = /^[^\s@<>,;"]+@[^\s@<>,;"]+$/

export const isAddress = (text: string): boolean => SHAPE.test(text)

export function written(one: Contact): string {
  if (one.name === '' || one.name === one.address) return one.address
  return /[,;"<>@]/.test(one.name) ? `"${one.name.replaceAll('"', '')}" <${one.address}>` : `${one.name} <${one.address}>`
}

function read(part: string): Contact | null {
  const text = part.trim()
  if (text === '') return null
  const named = /^(.*)<([^<>]*)>$/.exec(text)
  if (!named) return { name: '', address: text }
  return { name: (named[1] ?? '').trim().replace(/^"(.*)"$/, '$1'), address: (named[2] ?? '').trim() }
}

export type Entry = { id: string; title: string; description?: string; typed?: boolean; invalid?: boolean }

export const entryOf = (one: Contact): Entry => ({
  id: one.address,
  title: one.name || one.address,
  ...(one.name !== '' && { description: one.address }),
  ...(!isAddress(one.address) && { invalid: true }),
})

export function contactOf(one: Entry): Contact {
  if (one.typed) return read(one.title) ?? { name: '', address: one.title }
  return { name: one.description ? one.title : '', address: one.id }
}

export const nameOf = (one: Contact): string => one.name || one.address

export const same = (one: Contact, other: Contact): boolean => one.address.toLowerCase() === other.address.toLowerCase()

export function once(people: Contact[], without: Contact[] = []): Contact[] {
  return people.filter((one, at) => one.address !== '' && !without.some((other) => same(one, other)) && people.findIndex((other) => same(one, other)) === at)
}
