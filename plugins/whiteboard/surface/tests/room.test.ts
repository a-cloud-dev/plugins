import { afterEach, describe, expect, it } from 'vitest'
import { adding, removing, setting } from '../model/board.ts'
import type { Thing } from '../model/thing.ts'
import { box, Drive, Hall, isEven, sit, text, until, type Desk } from './stand.ts'

let there: Desk[] = []
afterEach(() => {
  there.forEach(({ room }) => room.stop())
  there = []
})

async function together(hall: Hall, drive: Drive, people: readonly string[]): Promise<Desk[]> {
  there = await Promise.all(people.map((person) => sit(hall, drive, person)))
  await until(() => isEven(there))
  return there
}

const pick = (desks: readonly Desk[], at: number): Desk => {
  const desk = desks[at]
  if (!desk) throw new Error('nobody sits there')
  return desk
}
const many = (count: number, name: string): Thing[] => Array.from({ length: count }, (_, nth) => box(`${name}${nth}`, { x: nth }))
const saved = (drive: Drive, desk: Desk): boolean => JSON.stringify(drive.things.map(({ id, x, text: said }) => [id, x, said])) === JSON.stringify(desk.board.all().map(({ id, x, text: said }) => [id, x, said]))

describe('several people on one board', () => {
  it('see the same after everybody drew at once', async () => {
    const drive = new Drive(many(20, 'old'))
    const desks = await together(new Hall(), drive, ['1', '2', '3'])
    desks.forEach(({ change }, nth) => change(adding(many(30, `new${nth}-`))))
    desks.forEach(({ change }, nth) => change(setting([['old1', { x: 500 + nth }]])))
    await until(() => isEven(desks) && pick(desks, 0).board.size === 110)
    await until(() => saved(drive, pick(desks, 0)))
  })

  it('store at once though what others did arrives late', async () => {
    const hall = new Hall()
    const desks = await together(hall, new Drive(), ['1', '2', '3', '4', '5'])
    hall.late = 400
    hall.asked = 0
    desks.forEach(({ change }, nth) => change(adding(many(3, `new${nth}-`))))
    await until(() => hall.head >= 5, 300)
    await until(() => isEven(desks) && pick(desks, 0).board.size === 15)
  })

  it('keep both values when two people change one thing in two ways', async () => {
    const desks = await together(new Hall(), new Drive([box('a')]), ['1', '2'])
    pick(desks, 0).change(setting([['a', { x: 300 }]]))
    pick(desks, 1).change(setting([['a', { fill: '#ffe083' }]]))
    await until(() => isEven(desks) && pick(desks, 0).board.get('a')?.x === 300 && pick(desks, 0).board.get('a')?.fill === '#ffe083')
  })

  it('leave a deleted thing deleted when somebody else changes it', async () => {
    const desks = await together(new Hall(), new Drive([box('a')]), ['1', '2'])
    pick(desks, 0).change(removing(['a']))
    pick(desks, 1).change(setting([['a', { x: 9 }]]))
    await until(() => isEven(desks) && pick(desks, 1).board.size === 0)
  })

  it('lose and double nothing when one was away', async () => {
    const drive = new Drive(many(50, 'old'))
    const desks = await together(new Hall(), drive, ['1', '2', '3'])
    const away = pick(desks, 1)
    away.cut()
    away.change(adding(many(40, 'away')))
    away.change(setting([['old3', { text: 'away' }]]))
    pick(desks, 0).change(adding(many(40, 'here')))
    pick(desks, 2).change(removing(['old4']))
    await new Promise((done) => setTimeout(done, 200))
    away.back()
    await until(() => isEven(desks) && away.board.size === 129)
    expect(away.board.get('old3')?.text).toBe('away')
    await until(() => saved(drive, away))
  })

  it('saves as soon as the connection is back, not only at the next try', async () => {
    const [hall, drive] = [new Hall(), new Drive()]
    const desk = await sit(hall, drive, '1', true, 600_000)
    there = [desk]
    await until(() => isEven(there))
    drive.isAway = true
    desk.change(adding([box('a')]))
    await until(() => desk.room.store.get().saved === 'failed')
    desk.cut()
    drive.isAway = false
    desk.back()
    await until(() => saved(drive, desk) && desk.room.store.get().saved === 'saved')
  })

  it('go on from the file when the room forgot what was missed', async () => {
    const hall = new Hall()
    hall.most = 12
    const drive = new Drive(many(5, 'old'))
    const desks = await together(hall, drive, ['1', '2'])
    const away = pick(desks, 1)
    away.cut()
    away.change(adding(many(3, 'away')))
    for (let nth = 0; nth < 40; nth += 1) {
      pick(desks, 0).change(setting([['old1', { x: nth }]]))
      await new Promise((done) => setTimeout(done, 12))
    }
    await until(() => hall.snapshot !== null && pick(desks, 0).room.isQuiet)
    away.back()
    await until(() => isEven(desks) && away.board.size === 8 && away.board.get('old1')?.x === 39)
  })

  it('count a bundle once when its answer was lost', async () => {
    const hall = new Hall()
    const desks = await together(hall, new Drive(), ['1', '2'])
    let lost = 0
    hall.loses = () => (lost += 1) === 1
    pick(desks, 0).change(adding(many(3, 'a')))
    pick(desks, 1).change(adding(many(3, 'b')))
    await until(() => isEven(desks) && pick(desks, 1).board.size === 6)
    expect(lost).toBeGreaterThan(0)
  })
})

describe('what is written', () => {
  it('stays below the limit of one bundle and arrives whole', async () => {
    const drive = new Drive(many(5000, 'old'))
    const desks = await together(new Hall(), drive, ['1', '2'])
    pick(desks, 0).change(setting(many(5000, 'old').map(({ id }) => [id, { x: 1234.56, y: 2345.67 }])))
    pick(desks, 1).change(adding(Array.from({ length: 12 }, (_, nth) => box(`t${nth}`, { text: 'ä'.repeat(9000) }))))
    await until(() => isEven(desks) && pick(desks, 1).board.get('old4999')?.x === 1234.56 && pick(desks, 0).board.size === 5012)
  })

  it('takes in a drawing from a file that is too long for one bundle', async () => {
    const desks = await together(new Hall(), new Drive(), ['1', '2'])
    const points = Array.from({ length: 60_000 }, (_, at) => at + 0.25)
    pick(desks, 0).change(adding([box('long', { kind: 'pen', points, more: { other: 'x'.repeat(70_000) } })]))
    await until(() => isEven(desks) && (pick(desks, 1).board.get('long')?.points.length ?? 0) > 1000)
    expect(pick(desks, 0).room.store.get().refused).toBe(0)
  })

  it('goes on when one part is refused, and says so', async () => {
    const hall = new Hall()
    const desks = await together(hall, new Drive(), ['1', '2'])
    hall.refuses = (op) => op.includes('"bad"')
    pick(desks, 0).change(adding([...many(4, 'a'), box('bad'), ...many(4, 'c')]))
    await until(() => isEven(desks) && pick(desks, 1).board.size === 8 && pick(desks, 0).room.store.get().refused === 1, 25_000)
  }, 30_000)

  it('joins a change from outside with what was not saved yet', async () => {
    const drive = new Drive([box('a'), box('b')])
    const desks = await together(new Hall(), drive, ['1', '2'])
    drive.put([box('a', { text: 'outside' }), box('b'), box('c')])
    pick(desks, 1).change(setting([['b', { x: 77 }]]))
    await until(() => isEven(desks) && pick(desks, 0).board.size === 3 && pick(desks, 0).board.get('b')?.x === 77)
    expect(pick(desks, 1).board.get('a')?.text).toBe('outside')
    await until(() => saved(drive, pick(desks, 0)))
  })
})

describe('who comes later', () => {
  it('sees what is not in the file yet', async () => {
    const hall = new Hall()
    const drive = new Drive([box('a')])
    const desks = await together(hall, drive, ['1'])
    pick(desks, 0).change(adding(many(5, 'b')))
    await until(() => pick(desks, 0).room.isQuiet)
    const late = await sit(hall, drive, '2')
    there.push(late)
    await until(() => isEven([pick(desks, 0), late]) && late.board.size === 6)
    expect(text(late.board)).toBe(text(pick(desks, 0).board))
  })

  it('may only look when the file says so', async () => {
    const hall = new Hall()
    const drive = new Drive([box('a')])
    const desks = await together(hall, drive, ['1'])
    const reader = await sit(hall, drive, '2', false)
    there.push(reader)
    pick(desks, 0).change(setting([['a', { x: 5 }]]))
    await until(() => reader.board.get('a')?.x === 5)
    reader.change(setting([['a', { x: 50 }]]))
    await new Promise((done) => setTimeout(done, 100))
    expect(pick(desks, 0).board.get('a')?.x).toBe(5)
  })
})
