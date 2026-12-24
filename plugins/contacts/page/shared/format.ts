export type Texts = (key: string) => string

export const fill = (text: string, values: Record<string, string | number>): string => text.replace(/\{(\w+)\}/g, (whole, name: string) => String(values[name] ?? whole))

const MINUTE = 60
const HOUR = 3600
const DAY = 86_400
const WEEK = 604_800

export function when(t: Texts, at: string, now = Date.now()): string {
  const seconds = (new Date(at).getTime() - now) / 1000
  const ago = Math.abs(seconds)
  const relative = new Intl.RelativeTimeFormat(t('locale'), { numeric: 'auto' })
  if (ago < MINUTE) return relative.format(0, 'second')
  if (ago < HOUR) return relative.format(Math.round(seconds / MINUTE), 'minute')
  if (ago < DAY) return relative.format(Math.round(seconds / HOUR), 'hour')
  if (ago < WEEK) return relative.format(Math.round(seconds / DAY), 'day')
  return new Intl.DateTimeFormat(t('locale'), { dateStyle: 'medium' }).format(new Date(at))
}

export const moment = (t: Texts, at: string): string => new Intl.DateTimeFormat(t('locale'), { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(at))

export const day = (t: Texts, at: string): string => new Intl.DateTimeFormat(t('locale'), { dateStyle: 'medium', timeZone: 'UTC' }).format(new Date(at))

export const count = (t: Texts, amount: number): string => new Intl.NumberFormat(t('locale')).format(amount)

export const many = (t: Texts, key: string, amount: number, values: Record<string, string> = {}): string => fill(t(amount === 1 ? `${key}.one` : key), { ...values, n: count(t, amount) })
