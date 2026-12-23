import type { CalendarEnv } from '../state/env'

const UNITS = [
  [10080, 'week', 'weeks'],
  [1440, 'day', 'days'],
  [60, 'hour', 'hours'],
  [1, 'minute', 'minutes'],
] as const

export function alertLabel(minutes: number, t: CalendarEnv['t']): string {
  const unit = UNITS.find(([size]) => minutes > 0 && minutes % size === 0)
  if (!unit) return t('cal.notification.atStart')
  const [size, one, many] = unit
  const n = minutes / size
  return n === 1 ? t(`cal.notification.${one}`) : t(`cal.notification.${many}`, { n: String(n) })
}
