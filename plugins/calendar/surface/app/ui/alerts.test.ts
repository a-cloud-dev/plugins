import { expect, test } from 'vitest'
import { alertLabel } from './alerts'

const t = (key: string, gaps?: Record<string, string | number>) => `${key}${gaps ? ` ${gaps.n}` : ''}`

test('a reminder is named in its largest whole unit', () => {
  expect([0, 1, 30, 60, 90, 120, 1440, 2880, 10080].map((minutes) => alertLabel(minutes, t as Parameters<typeof alertLabel>[1]))).toEqual([
    'cal.notification.atStart',
    'cal.notification.minute',
    'cal.notification.minutes 30',
    'cal.notification.hour',
    'cal.notification.minutes 90',
    'cal.notification.hours 2',
    'cal.notification.day',
    'cal.notification.days 2',
    'cal.notification.week',
  ])
})
