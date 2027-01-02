import { useFormat, useT } from '@a-cloud/ui'
import type { Due } from '../generated.ts'

export const AHEAD = [0, 1, 3, 7, 14, 30]

const DAY = 86_400_000
const SOON = 7

export const daysLeft = (day: string, now = new Date()): number => {
  const today = Date.UTC(now.getFullYear(), now.getMonth(), now.getDate())
  return Math.round((Date.parse(`${day}T00:00:00Z`) - today) / DAY)
}

export function useDue() {
  const t = useT()
  const { fill, when } = useFormat()
  const signalOf = (due: Due) => {
    const left = daysLeft(due.day)
    if (due.done) return 'green' as const
    return left < 0 ? ('red' as const) : left <= SOON ? ('amber' as const) : ('gray' as const)
  }
  const saidOf = (due: Due): string => {
    const left = daysLeft(due.day)
    if (due.done) return t('due.done')
    if (left === 0) return t('due.today')
    return fill(left < 0 ? 'due.over' : 'due.on', { day: when(due.day, 'date') })
  }
  const aheadOf = (days: number): string => (days === 0 ? t('due.ahead.0') : days === 1 ? t('due.ahead.1') : fill('due.ahead', { days: String(days) }))
  return { signalOf, saidOf, aheadOf }
}
