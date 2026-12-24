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

export function since(t: Texts, at: string, now = Date.now()): string {
  const date = new Date(at)
  if (date.toDateString() !== new Date(now).toDateString()) return moment(t, at)
  return new Intl.DateTimeFormat(t('locale'), { timeStyle: 'short' }).format(date)
}

export const day = (t: Texts, date: string): string => new Intl.DateTimeFormat(t('locale'), { dateStyle: 'medium' }).format(new Date(`${date}T12:00:00`))

export const month = (t: Texts, at: string): string => new Intl.DateTimeFormat(t('locale'), { month: 'long', year: 'numeric' }).format(new Date(at))

export const count = (t: Texts, amount: number): string => new Intl.NumberFormat(t('locale')).format(amount)

export function size(t: Texts, bytes: number): string {
  const units = ['byte', 'kilobyte', 'megabyte', 'gigabyte']
  const step = Math.min(Math.floor(Math.log(Math.max(bytes, 1)) / Math.log(1000)), units.length - 1)
  return new Intl.NumberFormat(t('locale'), { style: 'unit', unit: units[step], unitDisplay: 'short', maximumFractionDigits: 1 }).format(bytes / 1000 ** step)
}

export const joined = (t: Texts, people: { name: string }[]): string => new Intl.ListFormat(t('locale'), { type: 'conjunction' }).format(people.map((one) => one.name))

export const named = (emoji: string, title: string): string => (emoji === '' ? title : `${emoji} ${title}`)

const LEFT_OUT = /(^|\s)(-|NOT\s+)("[^"]*"|\S+)|(^|\s)(OR|AND)(?=\s|$)/g

export const wordsOf = (query: string): string[] => (query.replace(/[„“”«»]/g, '"').replace(LEFT_OUT, ' ').match(/[\p{L}\p{N}]{1,100}/gu) ?? []).slice(0, 20)
