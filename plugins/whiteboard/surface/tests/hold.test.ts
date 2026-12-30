import { afterEach, describe, expect, it } from 'vitest'
import { carriedOf, carriedText, withLeft } from '../live/left.ts'
import { pauseOf } from '../live/settler.ts'
import { adding, setting } from '../model/board.ts'
import { laidName } from '../tools/clip.ts'
import { copies } from '../tools/editor.ts'
import { whenFirst } from '../tools/first.ts'
import { waysOf } from '../ui/Notices.tsx'
import { box, Drive, Hall, isEven, sit, until, type Desk } from './stand.ts'

let there: Desk[] = []
afterEach(() => {
  there.forEach(({ room }) => room.stop())
  there = []
})

async function joined(hall: Hall, drive: Drive, person: string, write = true, onEnd?: () => void): Promise<Desk> {
  const desk = await sit(hall, drive, person, write, 80, onEnd)
  there.push(desk)
  return desk
}

const idsOf = (things: readonly { id: string }[]): string[] => things.map(({ id }) => id).sort()

describe('unsent work of two boards', () => {
  it('is joined, the older first', async () => {
    const [hall, drive] = [new Hall(), new Drive([box('old')])]
    const first = await joined(hall, drive, '1')
    await until(() => isEven(there))
    hall.cut(first.seat())
    first.change(adding([box('a')]))
    hall.close(first.seat(), 'revoked')
    const second = await joined(hall, drive, '1')
    await until(() => isEven([second]))
    hall.cut(second.seat())
    second.change(setting([['old', { x: 7 }]]))
    hall.close(second.seat(), 'revoked')

    const text = [first, second].map(({ room }) => carriedText(room.left, room.whole().things))
    second.room.bring(carriedOf(text[0]).left)
    const third = await joined(hall, drive, '1')
    third.room.bring(carriedOf(text).left)
    await until(() => third.board.size === 2 && isEven([third]))

    expect(second.room.left).toHaveLength(2)
    expect(idsOf(second.room.whole().things)).toEqual(['a', 'old'])
    expect(third.board.get('old')?.x).toBe(7)
  })

  it('is whole in a copy even where the file cannot be read', async () => {
    const [hall, drive] = [new Hall(), new Drive([box('old', { text: 'Boats' }), box('untouched')])]
    const mine = await joined(hall, drive, '1')
    await until(() => isEven(there))
    hall.cut(mine.seat())
    mine.change(setting([['old', { x: 7 }]]))
    mine.change(adding([box('new')]))
    hall.close(mine.seat(), 'revoked')

    const { left, seen } = carriedOf(carriedText(mine.room.left, mine.room.whole().things))
    const things = withLeft(seen, left)
    expect(idsOf(things)).toEqual(['new', 'old'])
    expect(things.find(({ id }) => id === 'old')).toMatchObject({ text: 'Boats', x: 7 })
  })
})

describe('a board whose connection never comes', () => {
  it.each([true, false])('says so, offers a copy of what was made, and goes on when it comes (greeted: %s)', async (isGreeted) => {
    const [hall, drive] = [new Hall(), new Drive([box('old')])]
    hall.isShut = true
    hall.greets = isGreeted
    const mine = await joined(hall, drive, '1')
    mine.change(adding([box('new')]))
    await until(() => mine.room.store.get().state === 'cut')
    expect(waysOf(mine.room.store.get(), mine.room).mayCopy).toBe(true)
    expect(mine.room.isGreeted).toBe(isGreeted)

    hall.isShut = false
    mine.back()
    await until(() => isEven(there) && drive.things.length === 2)
    expect(idsOf(drive.things)).toEqual(['new', 'old'])
  })
})

describe('words that are being typed', () => {
  it.each(['closed', 'taken back'])('are in the unsent work of a board that is %s', async (how) => {
    const [hall, drive] = [new Hall(), new Drive([box('old')])]
    const field: { finish: () => void } = { finish: () => undefined }
    const mine = await joined(hall, drive, '1', true, () => field.finish())
    await until(() => isEven(there))
    field.finish = () => {
      field.finish = () => undefined
      if (mine.room.store.get().writes) mine.change(setting([['old', { text: 'Half a sen' }]]))
    }
    if (how === 'closed') hall.close(mine.seat(), 'revoked')
    else hall.allow(mine.seat(), false)

    expect(mine.room.store.get()).toMatchObject({ writes: false, left: true })
    expect(mine.room.whole().things[0]?.text).toBe('Half a sen')
  })
})

describe('a server that fails', () => {
  it.each([503, 429, 500, 410])('with %i drops nothing', async (fault) => {
    const [hall, drive] = [new Hall(), new Drive([box('old')])]
    const [mine, other] = [await joined(hall, drive, '1'), await joined(hall, drive, '2')]
    await until(() => isEven(there))
    let failed = 0
    hall.fault = fault
    hall.fails = () => {
      failed += 1
      return failed <= 5
    }
    mine.change(adding([box('new')]))
    await until(() => failed === 4)
    const during = waysOf(mine.room.store.get(), mine.room)
    await until(() => other.board.get('new') !== undefined && isEven(there))

    expect(during.mayCopy).toBe(true)
    expect(mine.room.store.get()).toMatchObject({ state: 'open', refused: 0 })
  })
})

describe('somebody who only says they may write', () => {
  it('does not keep a new board from beginning', async () => {
    const [hall, drive] = [new Hall(), new Drive([box('old')])]
    const liar = await hall.join('3', false).join({})
    await liar.presence({ key: '!', w: true, r: false })
    const mine = await joined(hall, drive, '1')
    await until(() => mine.room.store.get().state === 'open')
    mine.change(adding([box('new')]))
    await until(() => idsOf(drive.things).join() === 'new,old')
  })
})

describe('a board nobody may change just now', () => {
  it('is shown as it is, and read again in growing pauses', async () => {
    const [hall, drive] = [new Hall(), new Drive([box('old')])]
    const writer = await joined(hall, drive, '1')
    await until(() => isEven(there))
    writer.change(adding([box('new')]))
    await until(() => drive.things.length === 2)
    writer.room.stop()
    drive.put([box('elsewhere')])

    const reader = await joined(hall, drive, '2', false)
    await until(() => reader.room.store.get().state === 'open')
    expect(idsOf(reader.board.all())).toEqual(['elsewhere'])
    drive.put([box('newer')])
    await until(() => reader.board.get('newer') !== undefined)
    expect([0, 1, 2, 9].map((tries) => pauseOf(3000, tries))).toEqual([3000, 6000, 12_000, 60_000])

    const back = await joined(hall, drive, '1')
    back.change(adding([box('more')]))
    await until(() => isEven([back, reader]) && reader.board.size === 2)
  })
})

describe('a template', () => {
  it('is laid once, also where two windows open the board', async () => {
    const [hall, drive] = [new Hall(), new Drive()]
    const both = [await joined(hall, drive, '1'), await joined(hall, drive, '1')]
    const told: boolean[] = []
    for (const { room, board, change } of both) {
      whenFirst(room, board, (isEmpty) => {
        told.push(isEmpty)
        if (isEmpty) change(adding(copies([box('a'), box('b')], 1, 1, laidName)))
      })
    }
    await until(() => told.length === 2 && isEven(both))
    expect(told).toContain(true)
    expect(both[0]?.board.size).toBe(2)

    const late = await joined(hall, drive, '1')
    whenFirst(late.room, late.board, (isEmpty) => told.push(isEmpty))
    await until(() => told.length === 3)
    expect(told[2]).toBe(false)
  })
})
