const DAY = 86_400_000

export const startOfDay = (time: number): number => new Date(time).setHours(0, 0, 0, 0)

export const daysApart = (one: number, other: number): number => Math.round((startOfDay(one) - startOfDay(other)) / DAY)

export const sameDay = (one: string, other: string): boolean => daysApart(Date.parse(one), Date.parse(other)) === 0

export const timeOf = (at: string, locale: string): string => new Intl.DateTimeFormat(locale, { hour: 'numeric', minute: '2-digit' }).format(new Date(at))

export const monthOf = (at: string, locale: string): string => new Intl.DateTimeFormat(locale, { month: 'long', year: 'numeric' }).format(new Date(at))

export function dayOf(at: string, locale: string, now = Date.now()): string {
  const time = Date.parse(at)
  const apart = daysApart(time, now)
  if (apart >= -1 && apart <= 1) {
    const word = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' }).format(apart, 'day')
    return word.charAt(0).toUpperCase() + word.slice(1)
  }
  const isThisYear = new Date(time).getFullYear() === new Date(now).getFullYear()
  return new Intl.DateTimeFormat(locale, { weekday: 'long', day: 'numeric', month: 'long', ...(isThisYear ? {} : { year: 'numeric' }) }).format(new Date(time))
}

export function whenOf(at: string, locale: string, now = Date.now()): string {
  const apart = daysApart(Date.parse(at), now)
  if (apart === 0) return timeOf(at, locale)
  if (Math.abs(apart) === 1) return `${dayOf(at, locale, now)}, ${timeOf(at, locale)}`
  return new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'short', hour: 'numeric', minute: '2-digit' }).format(new Date(at))
}

export const offsetNow = (): number => new Date().getTimezoneOffset()

export const isoAt = (day: string, hours: number, minutes: number): string => {
  const [year = 0, month = 1, date = 1] = day.split('-').map(Number)
  return new Date(year, month - 1, date, hours, minutes).toISOString()
}

export const dayKey = (time: number): string => {
  const day = new Date(time)
  const two = (value: number) => String(value).padStart(2, '0')
  return `${day.getFullYear()}-${two(day.getMonth() + 1)}-${two(day.getDate())}`
}

export function shortOf(at: string, locale: string, now = Date.now()): string {
  const time = Date.parse(at)
  const apart = daysApart(time, now)
  if (apart === 0) return timeOf(at, locale)
  if (apart === -1) return dayOf(at, locale, now)
  if (apart > -7 && apart < 0) return new Intl.DateTimeFormat(locale, { weekday: 'short' }).format(new Date(time))
  return new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'numeric', ...(new Date(time).getFullYear() === new Date(now).getFullYear() ? {} : { year: '2-digit' }) }).format(new Date(time))
}

export function spanOf(seconds: number): string {
  const two = (value: number) => String(value).padStart(2, '0')
  const [hours, minutes, rest] = [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60, Math.floor(seconds) % 60]
  return hours > 0 ? `${hours}:${two(minutes)}:${two(rest)}` : `${minutes}:${two(rest)}`
}
