import type { Locale } from '@/i18n'

const dateCache = new Map<string, Intl.DateTimeFormat>()
const relCache = new Map<Locale, Intl.RelativeTimeFormat>()

function cachedDate(locale: Locale, key: string, options: Intl.DateTimeFormatOptions): Intl.DateTimeFormat {
  const id = `${locale}:${key}`
  const hit = dateCache.get(id)
  if (hit) return hit
  const created = new Intl.DateTimeFormat(locale, options)
  dateCache.set(id, created)
  return created
}

export function longDate(ms: number, locale: Locale): string {
  return cachedDate(locale, 'long', { weekday: 'long', day: 'numeric', month: 'long' }).format(ms)
}

export function clock(ms: number, locale: Locale): string {
  return cachedDate(locale, 'clock', { hour: '2-digit', minute: '2-digit' }).format(ms)
}

export function shortDay(ms: number, locale: Locale): string {
  return cachedDate(locale, 'short', { weekday: 'short', day: 'numeric', month: 'short' }).format(ms)
}

export function relative(targetMs: number, nowMs: number, locale: Locale): string {
  const minutes = Math.round((targetMs - nowMs) / 60_000)
  let formatter = relCache.get(locale)
  if (!formatter) {
    formatter = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' })
    relCache.set(locale, formatter)
  }
  if (Math.abs(minutes) < 60) return formatter.format(minutes, 'minute')
  return formatter.format(Math.round(minutes / 60), 'hour')
}
