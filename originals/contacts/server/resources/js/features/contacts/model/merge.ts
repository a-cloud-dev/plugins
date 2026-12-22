import type { Address, ContactFields, ContactView, LabeledValue } from '@/types/api'
import { fieldsOfView } from './draft'

function union<T>(lists: readonly (readonly T[])[], same: (a: T, b: T) => boolean): T[] {
  const out: T[] = []
  for (const item of lists.flat()) if (!out.some((known) => same(known, item))) out.push(item)
  return out
}

const sameValue = (a: LabeledValue, b: LabeledValue) => a.value.trim().toLowerCase() === b.value.trim().toLowerCase()
const sameAddress = (a: Address, b: Address) => [a.street, a.locality, a.postalCode, a.country].join('|').toLowerCase() === [b.street, b.locality, b.postalCode, b.country].join('|').toLowerCase()

function first(values: readonly string[]): string {
  return values.find((value) => value.trim() !== '') ?? ''
}

export function mergeFields(views: readonly ContactView[]): ContactFields {
  const all = views.map(fieldsOfView)
  const [lead] = all
  if (!lead) throw new Error('nothing to merge')
  return {
    fullName: first(all.map((entry) => entry.fullName)),
    prefix: first(all.map((entry) => entry.prefix)),
    givenName: first(all.map((entry) => entry.givenName)),
    middleName: first(all.map((entry) => entry.middleName)),
    familyName: first(all.map((entry) => entry.familyName)),
    suffix: first(all.map((entry) => entry.suffix)),
    nickname: first(all.map((entry) => entry.nickname)),
    organization: first(all.map((entry) => entry.organization)),
    jobTitle: first(all.map((entry) => entry.jobTitle)),
    emails: union(all.map((entry) => entry.emails), sameValue),
    phones: union(all.map((entry) => entry.phones), sameValue),
    urls: union(all.map((entry) => entry.urls), sameValue),
    addresses: union(all.map((entry) => entry.addresses), sameAddress),
    birthday: all.map((entry) => entry.birthday).find((day) => day !== null) ?? null,
    notes: all.map((entry) => entry.notes.trim()).filter(Boolean).join('\n\n'),
    labels: [...new Set(all.flatMap((entry) => entry.labels))],
    dates: union(all.map((entry) => entry.dates), sameValue),
    custom: union(all.map((entry) => entry.custom), sameValue),
    isFavorite: all.some((entry) => entry.isFavorite),
  }
}
