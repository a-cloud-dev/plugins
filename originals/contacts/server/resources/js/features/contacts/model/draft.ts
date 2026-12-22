import type { Address, ContactFields, ContactPatch, ContactView, LabeledValue } from '@/types/api'

export type ValueList = 'emails' | 'phones' | 'urls' | 'dates' | 'custom'

export function blankFields(): ContactFields {
  return {
    fullName: '',
    prefix: '',
    givenName: '',
    middleName: '',
    familyName: '',
    suffix: '',
    nickname: '',
    organization: '',
    jobTitle: '',
    emails: [],
    phones: [],
    addresses: [],
    urls: [],
    birthday: null,
    notes: '',
    labels: [],
    dates: [],
    custom: [],
    isFavorite: false,
  }
}

export function composeName(fields: Pick<ContactFields, 'prefix' | 'givenName' | 'middleName' | 'familyName' | 'suffix'>): string {
  return [fields.prefix, fields.givenName, fields.middleName, fields.familyName, fields.suffix]
    .map((part) => part.trim())
    .filter(Boolean)
    .join(' ')
}

function splitFullName(fullName: string): { givenName: string; familyName: string } {
  const words = fullName.trim().split(/\s+/).filter(Boolean)
  if (words.length < 2) return { givenName: words[0] ?? '', familyName: '' }
  return { givenName: words.slice(0, -1).join(' '), familyName: words[words.length - 1] ?? '' }
}

export function fieldsOfView(view: ContactView): ContactFields {
  const { fullName, prefix, givenName, middleName, familyName, suffix, nickname, organization, jobTitle, emails, phones, addresses, urls, birthday, notes, labels, dates, custom, isFavorite } = view
  const structured = [prefix, givenName, middleName, familyName, suffix].some((part) => part.trim() !== '')
  const names = structured || fullName.trim() === '' ? { givenName, familyName } : splitFullName(fullName)
  return { fullName, prefix, givenName: names.givenName, middleName, familyName: names.familyName, suffix, nickname, organization, jobTitle, emails, phones, addresses, urls, birthday, notes, labels, dates, custom, isFavorite }
}

function keepValues(rows: readonly LabeledValue[]): LabeledValue[] {
  return rows.map((row) => ({ label: row.label, value: row.value.trim() })).filter((row) => row.value !== '')
}

function keepAddresses(rows: readonly Address[]): Address[] {
  return rows
    .map((row) => ({ ...row, street: row.street.trim(), locality: row.locality.trim(), region: row.region.trim(), postalCode: row.postalCode.trim(), country: row.country.trim() }))
    .filter((row) => [row.street, row.locality, row.region, row.postalCode, row.country].some((part) => part !== ''))
}

export function displayName(fields: ContactFields): string {
  const composed = composeName(fields)
  if (composed) return composed
  return fields.fullName.trim() || fields.organization.trim() || fields.emails[0]?.value || fields.phones[0]?.value || ''
}

export function cleanFields(fields: ContactFields): ContactFields {
  const composed = composeName(fields)
  return {
    ...fields,
    prefix: fields.prefix.trim(),
    givenName: fields.givenName.trim(),
    middleName: fields.middleName.trim(),
    familyName: fields.familyName.trim(),
    suffix: fields.suffix.trim(),
    nickname: fields.nickname.trim(),
    organization: fields.organization.trim(),
    jobTitle: fields.jobTitle.trim(),
    emails: keepValues(fields.emails),
    phones: keepValues(fields.phones),
    urls: keepValues(fields.urls),
    dates: keepValues(fields.dates),
    custom: fields.custom.map((row) => ({ label: row.label.trim(), value: row.value.trim() })).filter((row) => row.value !== ''),
    addresses: keepAddresses(fields.addresses),
    birthday: fields.birthday === '' ? null : fields.birthday,
    fullName: composed || fields.fullName.trim(),
  }
}

export function isBlank(fields: ContactFields): boolean {
  return displayName(cleanFields(fields)) === '' && cleanFields(fields).addresses.length === 0 && fields.notes.trim() === ''
}

const KEYS: readonly (keyof ContactFields)[] = ['fullName', 'prefix', 'givenName', 'middleName', 'familyName', 'suffix', 'nickname', 'organization', 'jobTitle', 'emails', 'phones', 'addresses', 'urls', 'birthday', 'notes', 'labels', 'dates', 'custom', 'isFavorite']

export function changedKeys(base: ContactFields, next: ContactFields): (keyof ContactFields)[] {
  return KEYS.filter((key) => JSON.stringify(base[key]) !== JSON.stringify(next[key]))
}

export function patchOf(base: ContactFields, next: ContactFields, photo?: string | null): ContactPatch {
  const cleanBase = cleanFields(base)
  const cleaned = cleanFields(next)
  const patch: ContactPatch = {}
  for (const key of changedKeys(cleanBase, cleaned)) Object.assign(patch, { [key]: cleaned[key] })
  if (photo !== undefined) patch.photo = photo
  return patch
}

export function hasChanges(base: ContactFields, next: ContactFields, photo?: string | null): boolean {
  return Object.keys(patchOf(base, next, photo)).length > 0
}
