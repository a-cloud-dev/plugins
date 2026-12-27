import { expect, test } from 'vitest'
import { FULL_RIGHTS, type CalendarInfo } from '@/app/engine/model'
import { LABEL_SIGNALS, SIGNAL_LIGHT, type Signal } from '@/ui/theme/signal'
import { signalsOf } from './signals.ts'

const home = (id: string, signal: Signal, owner: string | null): CalendarInfo => ({ id, name: id, color: SIGNAL_LIGHT[signal], kind: 'personal', rights: FULL_RIGHTS, isVisible: true, owner, leavable: false, timeZone: null })

test('own calendars keep their colour, another person with the same one gets a free one', () => {
  const signals = signalsOf([home('mara', 'blue', 'mara'), home('own', 'blue', null), home('oskar', 'blue', 'oskar'), home('priya', 'red', 'priya')])
  expect(signals.get('own')).toBe('blue')
  expect(new Set(signals.values()).size).toBe(4)
})

test('a person keeps the colour, whatever order the calendars come in', () => {
  const homes = [home('10', 'blue', 'oskar'), home('9', 'blue', 'priya'), home('1', 'blue', null)]
  expect(new Map([...signalsOf(homes)].sort())).toEqual(new Map([...signalsOf([...homes].reverse())].sort()))
})

test('a colour comes twice only when none is free', () => {
  const many = LABEL_SIGNALS.map((_, at) => home(`p${at}`, 'green', `p${at}`))
  expect(new Set(signalsOf(many).values()).size).toBe(LABEL_SIGNALS.length)
  expect(signalsOf([...many, home('last', 'green', 'last')]).get('last')).toBe('green')
})
