export type Texts = (key: string) => string

export const fill = (text: string, values: Record<string, string | number>): string => text.replace(/\{(\w+)\}/g, (whole, name: string) => String(values[name] ?? whole))

export const count = (t: Texts, amount: number): string => new Intl.NumberFormat(t('locale')).format(amount)

export const many = (t: Texts, key: string, n: number): string => fill(t(`${key}.${n === 1 ? 'one' : 'more'}`), { n: count(t, n) })

const made = new Map<string, Intl.DateTimeFormat>()

function format(t: Texts, name: string, options: Intl.DateTimeFormatOptions, at: Date): string {
  const key = `${t('locale')} ${name}`
  const held = made.get(key) ?? new Intl.DateTimeFormat(t('locale'), options)
  made.set(key, held)
  return held.format(at)
}

export const isByMail = (link: string): boolean => /^mailto:/i.test(link)

export function addressOf(link: string): string {
  const [address = ''] = link.slice('mailto:'.length).split('?')
  try {
    return decodeURIComponent(address)
  } catch {
    return address
  }
}

export const leaveSaid = (t: Texts, link: string, state: string): string => t(state === 'done' && isByMail(link) ? 'leave.asked' : `leave.${state}`)

export const leaveWhy = (t: Texts, link: string): string => (isByMail(link) ? fill(t('leave.mail'), { address: addressTitle(addressOf(link)) }) : t('leave.why'))

export function short(t: Texts, at: string, now = new Date()): string {
  const day = new Date(at)
  if (day.toDateString() === now.toDateString()) return format(t, 'time', { hour: 'numeric', minute: '2-digit' }, day)
  if (day.getFullYear() === now.getFullYear()) return format(t, 'day', { day: 'numeric', month: 'short' }, day)
  return format(t, 'year', { day: '2-digit', month: '2-digit', year: '2-digit' }, day)
}

export const full = (t: Texts, at: string): string => format(t, 'full', { weekday: 'short', day: 'numeric', month: 'long', year: 'numeric', hour: 'numeric', minute: '2-digit' }, new Date(at))

export const soon = (t: Texts, at: string): string => format(t, 'soon', { weekday: 'short', day: 'numeric', month: 'short', hour: 'numeric', minute: '2-digit' }, new Date(at))

export const times = (t: Texts, start: string, end: string): string => new Intl.DateTimeFormat(t('locale'), { hour: 'numeric', minute: '2-digit' }).formatRange(new Date(start), new Date(end))

const isHere = (zone: string) => zone === '' || zone === new Intl.DateTimeFormat().resolvedOptions().timeZone

export function span(t: Texts, start: string, end: string, wholeDay: boolean, zone = 'UTC'): string {
  const day = { weekday: 'short', day: 'numeric', month: 'long', year: 'numeric' } as const
  const [from, to] = [new Date(start), new Date(end)]
  if (!wholeDay) {
    const isReal = zone === 'UTC'
    const said = new Intl.DateTimeFormat(t('locale'), { ...day, hour: 'numeric', minute: '2-digit', ...(isReal ? {} : { timeZone: 'UTC' }) }).formatRange(from, to)
    return isReal || isHere(zone) ? said : `${said} (${zone})`
  }
  const last = new Date(Math.max(from.getTime(), to.getTime() - 1))
  return new Intl.DateTimeFormat(t('locale'), { ...day, timeZone: 'UTC' }).formatRange(from, last)
}

export function size(t: Texts, bytes: number): string {
  const units = ['B', 'KB', 'MB', 'GB']
  let at = 0
  let left = bytes
  while (left >= 1000 && at < units.length - 1) {
    left /= 1000
    at += 1
  }
  return `${new Intl.NumberFormat(t('locale'), { maximumFractionDigits: left < 10 && at > 0 ? 1 : 0 }).format(left)} ${units[at]}`
}

const HEADLINE = 400
const ENDING = 40
export const headline = (text: string, most = HEADLINE): string => (text.length > most ? `${text.slice(0, most).trimEnd()}…` : text)
export const portions = <T>(all: T[], size: number): T[][] => Array.from({ length: Math.ceil(all.length / size) }, (_, at) => all.slice(at * size, (at + 1) * size))

export const MOST_FILES = 200

export const fileTitle = (name: string): string => (name.length > HEADLINE ? `${name.slice(0, HEADLINE - ENDING)}…${name.slice(-ENDING)}` : name)

export const domainTitle = (domain: string, most = HEADLINE): string => (domain.length > most ? `…${domain.slice(1 - most)}` : domain)

export function addressTitle(address: string, most = HEADLINE): string {
  if (address.length <= most) return address
  const at = address.lastIndexOf('@')
  if (at < 0) return domainTitle(address, most)
  const domain = domainTitle(address.slice(at + 1), most - 2)
  return `${address.slice(0, most - 2 - domain.length)}…@${domain}`
}
