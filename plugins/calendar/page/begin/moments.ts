import type { BegunMoment } from '@a-cloud/ui/begin'

export type Stamp = { date: string; time: string }

export const HERE = Intl.DateTimeFormat().resolvedOptions().timeZone

const two = (value: number) => String(value).padStart(2, '0')

const stampOf = (at: Date): Stamp => ({ date: `${at.getUTCFullYear()}-${two(at.getUTCMonth() + 1)}-${two(at.getUTCDate())}`, time: `${two(at.getUTCHours())}:${two(at.getUTCMinutes())}` })

export function stampOfMoment(moment: BegunMoment): Stamp {
  if ('day' in moment) return { date: moment.day, time: '' }
  return { date: moment.at.slice(0, 10), time: moment.at.slice(11, 16) }
}

export function later({ date, time }: Stamp, minutes: number): Stamp {
  const at = new Date(`${date}T${time || '00:00'}:00Z`)
  return stampOf(new Date(at.getTime() + minutes * 60_000))
}

export function nextHour(): Stamp {
  const now = new Date()
  const wall = Date.UTC(now.getFullYear(), now.getMonth(), now.getDate(), now.getHours() + 1)
  return stampOf(new Date(wall))
}

export function spanOf(from: BegunMoment | undefined, to: BegunMoment | undefined) {
  const isAllDay = from !== undefined && 'day' in from
  const start = from ? stampOfMoment(from) : nextHour()
  const end = to ? stampOfMoment(to) : isAllDay ? start : later(start, 60)
  const zone = from && 'zone' in from ? from.zone : HERE
  return { isAllDay, isProposed: from === undefined, start, end: isAllDay ? { date: end.date, time: '' } : end, zone }
}
