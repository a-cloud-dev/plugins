import { addressTitle, headline } from './format.ts'
import type { Contact } from './types.ts'

const SHAPE = /^[^\s@<>,;"]+@[^\s@<>,;"]+$/

const LONGEST_ADDRESS = 254
const NAME = 90

export const isAddress = (text: string): boolean => text.length <= LONGEST_ADDRESS && SHAPE.test(text)

export function written({ name, address }: Contact): string {
  const one = { name: headline(name, NAME), address: addressTitle(address, LONGEST_ADDRESS) }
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

const GROUP = 'group:'
export const groupKey = (id: string): string => GROUP + id
export const groupOf = ({ address }: Contact): string => (address.startsWith(GROUP) && !address.includes('@') ? address.slice(GROUP.length) : '')
export const titleOf = (one: Contact): string => (groupOf(one) === '' ? addressTitle(one.address) : headline(one.name))

export type Suggested = Contact & { group?: { id: string; count: number } }
export type Entry = { id: string; title: string; description?: string; typed?: boolean; invalid?: boolean }

export const entryOf = (one: Contact): Entry => ({
  id: addressTitle(one.address),
  title: headline(one.name) || addressTitle(one.address),
  ...(one.name !== '' && { description: addressTitle(one.address) }),
  ...(!isAddress(one.address) && { invalid: true }),
})

export function contactOf(one: Entry): Contact {
  if (one.typed) return read(one.title) ?? { name: '', address: one.title }
  return { name: one.description ? one.title : '', address: one.id }
}

export const nameOf = (one: Contact): string => headline(one.name, NAME) || addressTitle(one.address, NAME)

export const same = (one: Contact, other: Contact): boolean => one.address.toLowerCase() === other.address.toLowerCase()

export function once(people: Contact[], without: Contact[] = []): Contact[] {
  const known = new Set(['', ...without.map((one) => one.address.toLowerCase())])
  return people.filter(({ address }) => {
    const key = address.toLowerCase()
    return known.has(key) ? false : Boolean(known.add(key))
  })
}
