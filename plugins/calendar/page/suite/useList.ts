import { useState } from '@a-cloud/ui'
import { LIST_DAYS, longerList } from '@/state/range'

const MOST_ENTRIES = 1000

export function useList(day: number) {
  const [held, hold] = useState({ day, days: LIST_DAYS, visit: 0 })
  const days = held.day === day ? held.days : LIST_DAYS
  return {
    days,
    visit: held.visit,
    fromTop: () => hold({ day, days: LIST_DAYS, visit: held.visit + 1 }),
    longer: (entries: number) => entries < MOST_ENTRIES && hold({ day, days: longerList(days), visit: held.visit }),
  }
}
