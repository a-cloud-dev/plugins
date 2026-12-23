import { MS_DAY } from '../engine/time'

const formatters = new Map<string, Intl.DateTimeFormat>()

export function longDate(day: number, locale: string, hasYear = true): string {
  const key = `${locale}:${hasYear}`
  const known = formatters.get(key) ?? new Intl.DateTimeFormat(locale, { timeZone: 'UTC', day: 'numeric', month: 'long', ...(hasYear ? { year: 'numeric' } : {}) })
  formatters.set(key, known)
  return known.format(day * MS_DAY)
}
