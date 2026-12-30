import { afterEach, describe, expect, it } from 'vitest'
import { adding, setting } from '../model/board.ts'
import { entryOf, Log } from '../live/log.ts'
import { beginText, markText } from '../model/change.ts'
import { box, Drive, Hall, isEven, sit, until, type Desk } from './stand.ts'

let there: Desk[] = []
afterEach(() => {
  there.forEach(({ room }) => room.stop())
  there = []
})

const kill = (desk: Desk): void => {
  desk.cut()
  desk.room.stop()
}
const boxes = (name: string, count: number) => adding(Array.from({ length: count }, (_, nth) => box(`${name}${nth}`)))
const ids = (drive: Drive): string[] => drive.things.map(({ id }) => id).sort()
const wanted = (parts: readonly [string, number][]): string[] => parts.flatMap(([name, count]) => Array.from({ length: count }, (_, nth) => `${name}${nth}`)).sort()

async function opened(hall: Hall, drive: Drive, count: number): Promise<[Desk, ...Desk[]]> {
  const [first, ...others] = [await sit(hall, drive, '1'), ...(await Promise.all(Array.from({ length: count - 1 }, (_, nth) => sit(hall, drive, String(nth + 2)))))]
  if (!first) throw new Error('nobody')
  there = [first, ...others]
  await until(() => isEven(there))
  return [first, ...others]
}

const settledOn = (drive: Drive, parts: readonly [string, number][]) => until(() => JSON.stringify(ids(drive)) === JSON.stringify(wanted(parts)))

describe('every confirmed step is in the file, once', () => {
  it.each(['onStoring', 'onStored'] as const)('when the window that saves is closed in the middle (%s)', async (when) => {
    const [hall, drive] = [new Hall(), new Drive([box('old0')])]
    const [first, second] = await opened(hall, drive, 2)
    drive[when] = () => {
      drive[when] = null
      kill(first)
      there = there.filter((desk) => desk !== first)
    }
    first.change(boxes('a', 5))
    second?.change(boxes('b', 5))
    await settledOn(drive, [['old', 1], ['a', 5], ['b', 5]])
    await until(() => isEven(there))
  })

  it.each(['onStoring', 'onStored'] as const)('when the only window is closed in the middle and somebody opens the board later (%s)', async (when) => {
    const [hall, drive] = [new Hall(), new Drive()]
    const [only] = await opened(hall, drive, 1)
    drive[when] = () => {
      drive[when] = null
      kill(only)
    }
    only.change(boxes('a', 7))
    await until(() => drive[when] === null && drive.saves === 1)
    const later = await sit(hall, drive, '2')
    there = [later]
    await until(() => isEven(there) && later.board.size === 7)
    later.change(boxes('b', 2))
    await settledOn(drive, [['a', 7], ['b', 2]])
  })

  it('when two windows both think it is their turn', async () => {
    const [hall, drive] = [new Hall(), new Drive()]
    const desks = await opened(hall, drive, 3)
    desks.forEach((desk, nth) => desk.change(boxes(`d${nth}-`, 6)))
    await until(() => isEven(desks))
    await Promise.all(desks.map(({ room }) => room.keep()))
    desks[0].change(setting([['d0-1', { x: 44 }]]))
    await Promise.all(desks.map(({ room }) => room.keep()))
    await settledOn(drive, [['d0-', 6], ['d1-', 6], ['d2-', 6]])
    await until(() => isEven(desks) && drive.things.find(({ id }) => id === 'd0-1')?.x === 44)
  })

  it('when the file was replaced while somebody was away', async () => {
    const [hall, drive] = [new Hall(), new Drive([box('old0')])]
    const [first, away] = await opened(hall, drive, 2)
    away?.cut()
    away?.change(boxes('a', 4))
    drive.put([box('new0'), box('new1')])
    first.change(boxes('b', 3))
    await until(() => isEven([first]) && first.board.size === 5)
    away?.back()
    await settledOn(drive, [['new', 2], ['a', 4], ['b', 3]])
    await until(() => isEven(there))
    expect(new Set(ids(drive)).size).toBe(9)
  })

  it('soon after the line is back, though a save was lost with it', async () => {
    const [hall, drive] = [new Hall(), new Drive()]
    const desk = await sit(hall, drive, '1', true, 600_000)
    there = [desk]
    await until(() => isEven(there))
    drive.isAway = true
    drive.onFailing = () => {
      drive.onFailing = null
      desk.cut()
      desk.back()
      drive.isAway = false
    }
    desk.change(boxes('a', 3))
    await settledOn(drive, [['a', 3]])
  })

  it('when the only one who saves was away and others may only look', async () => {
    const [hall, drive] = [new Hall(), new Drive([box('old0')])]
    const [writer] = await opened(hall, drive, 1)
    const reader = await sit(hall, drive, '9', false)
    there.push(reader)
    drive.isAway = true
    writer.change(boxes('a', 3))
    await until(() => reader.board.size === 4)
    kill(writer)
    there = [reader]
    drive.isAway = false
    await reader.room.keep()
    await new Promise((done) => setTimeout(done, 250))
    expect(drive.saves).toBe(0)
    const later = await sit(hall, drive, '2')
    there.push(later)
    await settledOn(drive, [['old', 1], ['a', 3]])
  })
})

describe('the beginning of a board', () => {
  it('is written once though several open it at the same moment', async () => {
    const [hall, drive] = [new Hall(), new Drive([box('old0')])]
    hall.late = 40
    there = await Promise.all(['1', '2', '3', '4', '5', '6'].map((person) => sit(hall, drive, person)))
    await until(() => isEven(there) && there.every(({ board }) => board.size === 1))
    expect(hall.ops.filter(({ data }) => data === beginText('1'))).toHaveLength(1)
  })

  it('is not undone by a mark of a save from before it', () => {
    const log = new Log()
    const told = [beginText('1'), beginText('3'), markText({ version: '2', upto: 1 })]
    told.forEach((data, at) => log.add(entryOf({ seq: at + 1, batch: `a.${at + 1}`, data })))
    expect(log.anchor('2')).toBeNull()
    expect(log.anchor('3')).toBe(2)
  })
})
