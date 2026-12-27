import type { Mark } from '@a-cloud/ui'
import type { Address, Fields, Labeled } from './types.ts'
import { short, type Texts } from './format.ts'

export const KINDS: Record<string, string[]> = {
  emails: ['home', 'work', 'other'],
  phones: ['mobile', 'home', 'work', 'main', 'fax', 'other'],
  addresses: ['home', 'work', 'other'],
  sites: ['home', 'work', 'blog', 'profile', 'other'],
  chats: ['signal', 'whatsapp', 'telegram', 'matrix', 'threema', 'other'],
  dates: ['anniversary', 'other'],
  relations: ['spouse', 'partner', 'child', 'mother', 'father', 'parent', 'brother', 'sister', 'friend', 'relative', 'manager', 'assistant', 'other'],
  custom: [],
}

const KNOWN = new Set(Object.values(KINDS).flat())

export const isKnown = (label: string): boolean => KNOWN.has(label)

export const labelName = (t: Texts, label: string): string => (isKnown(label) ? t(`kind.${label}`) : label)

export const face = (id: number | null, photo: boolean, name: string): Extract<Mark, { kind: 'avatar' }> => ({ kind: 'avatar', name: short(name, 100) || '?', ...(photo && id !== null ? { file: `photo-${id}` } : {}) })

export const work = (person: { job: string; company: string }): string => [person.job, person.company].filter((part) => part !== '').join(', ')

export const role = (fields: Fields): string => [fields.job, fields.department, fields.company].filter((part) => part !== '').join(' · ')

export function lines(address: Address): string {
  const town = [address.code, address.city].filter((part) => part !== '').join(' ')
  return [address.street, address.extended, town, address.region, address.country].filter((part) => part !== '').join(', ')
}

export const mapPath = (address: Address): string => `https://www.openstreetmap.org/search?query=${encodeURIComponent(lines({ ...address, extended: '' }))}`

export const mailPath = (value: string): string => `mailto:${encodeURIComponent(value).replaceAll('%40', '@')}`

export const phonePath = (value: string): string => `tel:${value.replace(/[^\d+*#,;]/g, '')}`

export const smsPath = (value: string): string => phonePath(value).replace('tel:', 'sms:')

export function sitePath(value: string): string | null {
  if (/^https?:\/\/\S+$/i.test(value)) return value
  return /^[\w-]+(\.[\w-]+)+(\/\S*)?$/.test(value) ? `https://${value}` : null
}

const CHATS: Partial<Record<string, (value: string) => string>> = {
  whatsapp: (value) => `https://wa.me/${value.replace(/\D/g, '')}`,
  telegram: (value) => `https://t.me/${encodeURIComponent(value.replace(/^@/, ''))}`,
  matrix: (value) => `https://matrix.to/#/${encodeURIComponent(value)}`,
  signal: (value) => `https://signal.me/#p/${encodeURIComponent(value.replace(/[^\d+]/g, ''))}`,
  threema: (value) => `https://threema.id/${encodeURIComponent(value)}`,
}

export function chatPath(entry: Labeled): string | null {
  const bare = entry.value.replace(/^[\w-]+:(?!\/\/)/, '')
  const make = CHATS[entry.label.toLowerCase()]
  return make && bare !== '' ? make(bare) : sitePath(entry.value)
}

export function ageOn(birthday: string, today = new Date()): number | null {
  const [year, month, day] = birthday.split('-').map(Number)
  if (birthday.startsWith('--') || !year || !month || !day) return null
  const passed = today.getMonth() + 1 > month || (today.getMonth() + 1 === month && today.getDate() >= day)
  const age = today.getFullYear() - year - (passed ? 0 : 1)
  return age >= 0 && age < 130 ? age : null
}

export function shownDay(t: Texts, value: string): string {
  const without = value.startsWith('--')
  const date = new Date(without ? `2000-${value.slice(2)}T12:00:00` : `${value}T12:00:00`)
  if (Number.isNaN(date.getTime())) return value
  return new Intl.DateTimeFormat(t('locale'), without ? { day: 'numeric', month: 'long' } : { dateStyle: 'long' }).format(date)
}

export const fullName = (fields: Fields): string => [fields.prefix, fields.given, fields.middle, fields.family, fields.suffix].filter((part) => part.trim() !== '').join(' ')

export function changes(before: Fields, after: Fields): Partial<Fields> {
  const names = Object.keys(before) as (keyof Fields)[]
  return Object.fromEntries(names.filter((name) => JSON.stringify(before[name]) !== JSON.stringify(after[name])).map((name) => [name, after[name]]))
}

const MOST_IN_LINK = 1900
const MOST_IN_FIELD = 15_000

export function inFields(addresses: string[]): string[] {
  const fields: string[] = []
  for (const address of addresses) {
    const last = fields.at(-1)
    if (last === undefined || last.length + address.length > MOST_IN_FIELD) fields.push(address)
    else fields[fields.length - 1] = `${last}, ${address}`
  }
  return fields
}

export function mailToAll(addresses: string[]): string | null {
  const href = `mailto:?bcc=${addresses.map(encodeURIComponent).join(',')}`
  return addresses.length === 0 || href.length > MOST_IN_LINK ? null : href
}
