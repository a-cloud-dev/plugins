import { short } from './format.ts'
import { changes, fullName } from './people.ts'
import { NOTHING, type Address, type Fields, type Labeled } from './types.ts'

const kept = (entries: Labeled[]): Labeled[] => entries.filter((entry) => entry.value.trim() !== '')
const isWritten = ({ label: _, ...address }: Address): boolean => Object.values(address).some((part) => part.trim() !== '')

export const cleaned = (fields: Fields): Fields => ({
  ...fields,
  emails: kept(fields.emails),
  phones: kept(fields.phones),
  sites: kept(fields.sites),
  chats: kept(fields.chats),
  dates: kept(fields.dates),
  relations: kept(fields.relations),
  custom: kept(fields.custom),
  addresses: fields.addresses.filter(isWritten),
})

export const patchOf = (before: Fields, after: Fields): Partial<Fields> => {
  const { name: _, ...patch } = changes(before, cleaned(after))
  return patch
}

export function started(name: string, label: string): Fields {
  const typed = name.trim()
  const words = typed.split(/\s+/)
  const labels = label === '' ? [] : [label]
  if (/^\S+@\S+$/.test(typed)) return { ...NOTHING, labels, emails: [{ label: '', value: typed }] }
  if (/^[+\d][\d\s()/-]{4,}$/.test(typed)) return { ...NOTHING, labels, phones: [{ label: 'mobile', value: typed }] }
  return words.length < 2 ? { ...NOTHING, labels, given: typed } : { ...NOTHING, labels, given: words.slice(0, -1).join(' '), family: words.at(-1) ?? '' }
}

export const isEmpty = (fields: Fields): boolean => {
  const { labels: _, starred: __, ...rest } = cleaned(fields)
  return Object.values(rest).every((value) => value.length === 0)
}

export const heading = (fields: Fields): string => short(fullName(fields) || fields.company)

export type Extra = 'names' | 'phonetic' | 'nickname' | 'file_as' | 'department' | 'sites' | 'chats' | 'dates' | 'relations' | 'custom'

export const EXTRAS: Extra[] = ['names', 'nickname', 'phonetic', 'file_as', 'department', 'sites', 'chats', 'dates', 'relations', 'custom']

type ListExtra = 'sites' | 'chats' | 'dates' | 'relations' | 'custom'

const LISTS: readonly Extra[] = ['sites', 'chats', 'dates', 'relations', 'custom']

export const isList = (extra: Extra): extra is ListExtra => LISTS.includes(extra)

const FILLED: Record<Extra, (fields: Fields) => boolean> = {
  names: (fields) => fields.prefix + fields.middle + fields.suffix !== '',
  phonetic: (fields) => fields.phonetic_given + fields.phonetic_family !== '',
  nickname: (fields) => fields.nickname !== '',
  file_as: (fields) => fields.file_as !== '',
  department: (fields) => fields.department !== '',
  sites: (fields) => fields.sites.length > 0,
  chats: (fields) => fields.chats.length > 0,
  dates: (fields) => fields.dates.length > 0,
  relations: (fields) => fields.relations.length > 0,
  custom: (fields) => fields.custom.length > 0,
}

export const filled = (fields: Fields): Extra[] => EXTRAS.filter((extra) => FILLED[extra](fields))
