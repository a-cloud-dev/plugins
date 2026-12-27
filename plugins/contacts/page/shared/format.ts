export type Texts = (key: string) => string

export const fill = (text: string, values: Record<string, string | number>): string => text.replace(/\{(\w+)\}/g, (whole, name: string) => String(values[name] ?? whole))

export const short = (text: string, most = 400): string => (text.length > most ? `${text.slice(0, most - 1).replace(/[\ud800-\udbff]$/, '')}…` : text)

const LONGEST_FIELD = 20_000

export const fits = (held: object | string): boolean => (typeof held === 'string' ? held.length <= LONGEST_FIELD : Object.values(held).every((one) => (typeof one === 'string' || (typeof one === 'object' && one !== null) ? fits(one) : true)))

const LONGEST_PATH = 2000
const EMPTY = ['tel:', 'sms:', 'mailto:']

export const link = (path: string | null, most = LONGEST_PATH): string | undefined => (path === null || path.length > most || EMPTY.includes(path) ? undefined : path)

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
