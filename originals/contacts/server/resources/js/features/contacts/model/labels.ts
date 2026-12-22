import type { ContactsKey } from '../messages'

const KNOWN: Record<string, ContactsKey> = {
  home: 'con.type.home',
  work: 'con.type.work',
  mobile: 'con.type.mobile',
  cell: 'con.type.mobile',
  main: 'con.type.main',
  fax: 'con.type.fax',
  anniversary: 'con.type.anniversary',
  other: 'con.type.other',
}

export function labelKey(label: string): ContactsKey | null {
  return KNOWN[label.toLowerCase()] ?? null
}

export function labelText(label: string, translate: (key: ContactsKey) => string): string {
  const key = labelKey(label)
  if (key) return translate(key)
  return label ? label.charAt(0).toUpperCase() + label.slice(1) : translate('con.type.other')
}

export function birthdayText(value: string, locale: string): string {
  const match = /^(\d{4}|-)-?(\d{2})-?(\d{2})$/.exec(value)
  if (!match) return value
  const year = match[1] === '-' ? null : Number(match[1])
  const date = Date.UTC(year ?? 2000, Number(match[2]) - 1, Number(match[3]))
  return new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'long', ...(year ? { year: 'numeric' } : {}), timeZone: 'UTC' }).format(date)
}
