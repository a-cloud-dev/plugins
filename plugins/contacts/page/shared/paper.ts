import { role, labelName, lines, shownDay } from './people.ts'
import type { Texts } from './format.ts'
import type { Fields, Labeled } from './types.ts'

export type OnPaper = { name: string; role: string; lines: [string, string][]; notes: string }

const MOST_AT_ONCE = 100_000

const named = (t: Texts, base: string, label: string): string => (label === '' ? t(base) : labelName(t, label))

export function onPaper(t: Texts, fields: Fields): OnPaper {
  const all = (base: string, entries: Labeled[]) => entries.map((entry): [string, string] => [named(t, base, entry.label), entry.value])
  const name = fields.name || fields.company || fields.emails[0]?.value || fields.phones[0]?.value || t('nameless')
  return {
    name,
    role: role(fields),
    lines: [
      ...all('field.phone', fields.phones),
      ...all('field.email', fields.emails),
      ...fields.addresses.map((address): [string, string] => [named(t, 'field.address', address.label), lines(address)]),
      ...all('field.site', fields.sites),
      ...all('field.chat', fields.chats),
      ...(fields.birthday === '' ? [] : [[t('field.birthday'), shownDay(t, fields.birthday)] as [string, string]]),
      ...fields.dates.map((entry): [string, string] => [named(t, 'field.date', entry.label), shownDay(t, entry.value)]),
      ...all('field.relation', fields.relations),
      ...fields.custom.map((entry): [string, string] => [entry.label || t('field.custom'), entry.value]),
    ],
    notes: fields.notes,
  }
}

export function inParcels(people: OnPaper[]): OnPaper[][] {
  const parcels: OnPaper[][] = []
  let size = MOST_AT_ONCE
  for (const person of people) {
    const more = JSON.stringify(person).length
    if (size + more > MOST_AT_ONCE) {
      parcels.push([])
      size = 0
    }
    parcels.at(-1)?.push(person)
    size += more
  }
  return parcels
}

export function parted(ids: number[], size = 100): number[][] {
  return Array.from({ length: Math.ceil(ids.length / size) }, (_, at) => ids.slice(at * size, (at + 1) * size))
}
