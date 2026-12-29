import { dateOf } from './months.ts'

export function dating(locale: string) {
  const zone = { timeZone: 'UTC' } as const
  const near = new Intl.DateTimeFormat(locale, { ...zone, weekday: 'long', day: 'numeric', month: 'long' })
  const far = new Intl.DateTimeFormat(locale, { ...zone, weekday: 'short', day: 'numeric', month: 'long', year: 'numeric' })
  const short = new Intl.DateTimeFormat(locale, { ...zone, weekday: 'short', day: 'numeric', month: 'short' })
  const shortFar = new Intl.DateTimeFormat(locale, { ...zone, day: 'numeric', month: 'short', year: 'numeric' })
  const month = new Intl.DateTimeFormat(locale, { ...zone, month: 'long', year: 'numeric' })
  const moment = new Intl.DateTimeFormat(locale, { ...zone, dateStyle: 'long', timeStyle: 'short' })
  const thisYear = new Date().getFullYear()
  return {
    day: (day: number, isShort: boolean) => {
      const date = dateOf(day)
      const isNear = date.getUTCFullYear() === thisYear
      return (isShort ? (isNear ? short : shortFar) : isNear ? near : far).format(date)
    },
    month: (year: number, at: number) => month.format(new Date(Date.UTC(year, at, 1))),
    moment: (seconds: number) => moment.format(new Date(seconds * 1000)),
  }
}

export type Dates = ReturnType<typeof dating>

export function lasting(seconds: number): string {
  const [hours, minutes, rest] = [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60, seconds % 60]
  const two = (number: number) => String(number).padStart(2, '0')
  return hours > 0 ? `${hours}:${two(minutes)}:${two(rest)}` : `${minutes}:${two(rest)}`
}
