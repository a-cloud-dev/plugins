import { expect, test } from 'vitest'
import { FULL_RIGHTS, type CalendarInfo } from '@/app/engine/model'
import { SIGNAL_LIGHT, type Signal } from '@/ui/theme/signal'
import { freeColour } from './colours.ts'
import { signalsOf } from './signals.ts'

const home = (id: string, signal: Signal, owner: string | null): CalendarInfo => ({ id, name: id, color: SIGNAL_LIGHT[signal], kind: 'personal', rights: FULL_RIGHTS, isVisible: true, owner, leavable: owner !== null, timeZone: null })
const homes = [home('own', 'blue', null), home('oskar', 'amber', 'oskar'), home('priya', 'pink', 'priya')]

test('a new calendar takes a colour nobody has and the others keep theirs', () => {
  const band = { ...home('band', 'blue', null), color: freeColour(homes) }
  const before = signalsOf(homes)
  const after = signalsOf([...homes, band])
  expect([...before.values()]).not.toContain(after.get('band'))
  expect(homes.map(({ id }) => after.get(id))).toEqual(homes.map(({ id }) => before.get(id)))
})

test('a colour the person chose stays, also when another calendar has it', () => {
  const twice = signalsOf([...homes, home('mia', 'blue', 'mia')])
  expect([twice.get('own'), twice.get('mia')]).toEqual(['blue', 'blue'])
})
