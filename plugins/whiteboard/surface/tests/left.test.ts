import { afterEach, describe, expect, it } from 'vitest'
import { carriedOf, carriedText } from '../live/left.ts'
import { adding, removing, setting } from '../model/board.ts'
import { waysOf } from '../ui/Notices.tsx'
import { box, Drive, Hall, isEven, sit, until, type Desk } from './stand.ts'

let there: Desk[] = []
afterEach(() => {
  there.forEach(({ room }) => room.stop())
  there = []
})

async function joined(hall: Hall, drive: Drive, person: string, write = true): Promise<Desk> {
  const desk = await sit(hall, drive, person, write)
  there.push(desk)
  return desk
}

async function two(things = [box('old'), box('gone')]) {
  const [hall, drive] = [new Hall(), new Drive(things)]
  const [mine, other] = [await joined(hall, drive, '1'), await joined(hall, drive, '2')]
  await until(() => isEven(there))
  return { hall, drive, mine, other }
}

const idsOf = (things: readonly { id: string }[]): string[] => things.map(({ id }) => id).sort()
const over = (from: Desk) => carriedOf(carriedText(from.room.left, from.room.whole().things)).left

describe('a room that was closed', () => {
  it('can only be looked at, at once', async () => {
    const { hall, mine } = await two()
    hall.close(mine.seat(), 'revoked')
    expect(mine.room.store.get()).toMatchObject({ state: 'closed', writes: false, left: false })
    expect(mine.room.isLosing).toBe(false)
  })

  it('hands what was not sent yet to the board that is opened again', async () => {
    const { hall, drive, mine, other } = await two()
    hall.cut(mine.seat())
    mine.change(adding([box('new')]))
    mine.change(setting([['old', { x: 40 }], ['gone', { x: 9 }]]))
    mine.change(setting([['new', { text: 'Boats' }]]))
    other.change(removing(['gone']))
    other.change(setting([['old', { y: 70 }]]))
    await until(() => isEven([other]))
    hall.close(mine.seat(), 'revoked')
    expect(mine.room.isLosing).toBe(true)

    const again = await joined(hall, drive, '1')
    again.room.bring(over(mine))
    await until(() => isEven([other, again]) && other.board.size === 2)

    expect(other.board.get('new')?.text).toBe('Boats')
    expect(other.board.get('old')).toMatchObject({ x: 40, y: 70 })
    expect(other.board.get('gone')).toBeUndefined()
    expect(again.room.store.get().left).toBe(false)
    await until(() => idsOf(drive.things).join() === 'new,old' && !again.room.isLosing)
  })

  it('does not bring a bundle twice whose answer was lost', async () => {
    const { hall, drive, mine, other } = await two()
    hall.refuses = () => {
      hall.refuses = null
      hall.cut(mine.seat())
      return false
    }
    mine.change(adding([box('new')]))
    await until(() => other.board.get('new') !== undefined)
    hall.close(mine.seat(), 'revoked')
    other.change(removing(['new']))
    await until(() => isEven([other]))
    expect(mine.room.left.map(({ batch }) => batch !== '')).toEqual([true])

    const again = await joined(hall, drive, '1')
    again.room.bring(over(mine))
    await until(() => isEven([other, again]))

    expect(again.board.get('new')).toBeUndefined()
  })

  it('hands over what the room forgot and the file does not have', async () => {
    const [hall, drive] = [new Hall(), new Drive([box('old')])]
    const mine = await joined(hall, drive, '1')
    await until(() => isEven(there))
    drive.isAway = true
    mine.change(adding([box('new')]))
    await until(() => mine.room.isQuiet && mine.board.size === 2)
    hall.close(mine.seat(), 'reverted')
    drive.isAway = false

    const again = await joined(hall, drive, '1')
    again.room.bring(over(mine))
    await until(() => idsOf(drive.things).join() === 'new,old')
  })

  it('keeps everything for a copy when the board may no longer be changed', async () => {
    const { hall, drive, mine } = await two()
    hall.cut(mine.seat())
    mine.change(adding([box('new')]))
    hall.close(mine.seat(), 'revoked')
    const reader = await joined(hall, drive, '1', false)
    reader.room.bring(over(mine))
    await until(() => reader.room.store.get().state === 'open')

    expect(idsOf(mine.room.whole().things)).toEqual(['gone', 'new', 'old'])
    expect(idsOf(reader.room.whole().things)).toEqual(['gone', 'new', 'old'])
    expect(reader.board.size).toBe(2)
    expect(reader.room.isLosing).toBe(true)
    reader.room.kept()
    expect(reader.room.isLosing).toBe(false)
  })
})

describe('a right to change that was taken back', () => {
  it('leaves the unsent work for a copy, and brings it when the right is back', async () => {
    const { hall, mine, other } = await two()
    hall.cut(mine.seat())
    mine.change(adding([box('new')]))
    mine.seat().write = false
    hall.back(mine.seat())
    await until(() => mine.room.store.get().left)
    expect(mine.board.size).toBe(2)
    expect(idsOf(mine.room.whole().things)).toEqual(['gone', 'new', 'old'])
    expect(waysOf(mine.room.store.get(), mine.room)).toEqual({ mayCopy: true, mayReopen: false })

    hall.allow(mine.seat(), true)
    await until(() => other.board.get('new') !== undefined && isEven([mine, other]) && !mine.room.isLosing)
  })
})

describe('a refusal that comes before the word about it', () => {
  it('is not taken for a lost connection', async () => {
    const { mine } = await two()
    mine.seat().write = false
    mine.change(adding([box('new')]))
    await until(() => mine.room.isQuiet)
    expect(mine.room.store.get()).toMatchObject({ state: 'open', refused: 1, left: false })
    expect(mine.room.isLosing).toBe(false)
  })

  it('keeps what was refused for a copy once the word comes', async () => {
    const { hall, mine } = await two()
    mine.seat().write = false
    mine.change(adding([box('new'), box('more')]))
    await until(() => mine.room.isQuiet)
    hall.allow(mine.seat(), false)
    expect(mine.room.store.get().left).toBe(true)
    expect(idsOf(mine.room.whole().things)).toEqual(['gone', 'more', 'new', 'old'])
  })
})

describe('the ways out', () => {
  it('offers to open again only where nothing is lost with it', async () => {
    const { hall, mine, other } = await two()
    hall.cut(mine.seat())
    mine.change(adding([box('new')]))
    hall.close(mine.seat(), 'updated')
    hall.close(other.seat(), 'updated')

    expect(waysOf(mine.room.store.get(), mine.room)).toEqual({ mayCopy: true, mayReopen: false })
    expect(waysOf(other.room.store.get(), other.room)).toEqual({ mayCopy: false, mayReopen: true })
    mine.room.kept()
    expect(waysOf(mine.room.store.get(), mine.room)).toEqual({ mayCopy: false, mayReopen: true })
  })
})
