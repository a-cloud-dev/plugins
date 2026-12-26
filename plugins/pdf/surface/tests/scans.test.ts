import { describe, expect, test } from 'vitest'
import { chosenScans, leansOf, readPages, scaleOf, wordsOf, type Reader } from '../pdf/scans.ts'

const picture = { close: () => undefined } as unknown as ImageBitmap
const row = (text: string, sure = 95): string => `5\t1\t1\t1\t1\t1\t100\t200\t300\t40\t${sure}\t${text}`
const GOOD = [row('Bootshaus'), row('Gerüst'), row('Rechnung')].join('\n')
const POOR = [row('|~', 20), row('eoq', 45)].join('\n')

function reading(read: (turn: number) => Promise<string>, pages: number[], stopped = new AbortController(), onRead = (_: number) => undefined as void) {
  let made = 0
  let ended = 0
  const start = (): Promise<Reader> => {
    made += 1
    return Promise.resolve({ learn: () => Promise.resolve(), read: async (_, turn) => ({ table: await read(turn), lean: 0 }), lean: async () => 0, stop: () => void (ended += 1) })
  }
  const work = { pages, readers: 2, start, models: () => Promise.resolve({}), picture: () => Promise.resolve({ picture, scale: 4 }), stopped: stopped.signal, onRead }
  return { found: readPages(work), made: () => made, ended: () => ended }
}

describe('words of a scan', () => {
  test('are placed in points and lose what nobody could read', () => {
    const table = [`4\t1\t1\t1\t1\t0\t0\t0\t9\t9\t-1\t`, row('Tür'), row('•', 40), row('xq', 12), row('  '), ''].join('\n')
    expect(wordsOf(table, 4)).toEqual([{ text: 'Tür', box: [25, 50, 75, 10], sure: 95 }])
  })

  test('are no taller than their line', () => {
    const at = (left: number, width: number, height: number, text: string) => `5\t1\t1\t1\t1\t1\t${left}\t0\t${width}\t${height}\t95\t${text}`
    const [first, second, third] = wordsOf([at(0, 100, 10, 'der'), at(101, 100, 10, 'Vorstand'), at(300, 50, 30, 'hat')].join('\n'), 1)
    expect([first?.box, second?.box, third?.box]).toEqual([[0, 0, 100, 10], [101, 0, 100, 10], [300, 9, 50, 12]])
  })

  test('are read at 300 dots an inch, on huge pages at less', () => {
    expect(scaleOf(595, 842)).toBeCloseTo(300 / 72)
    expect(scaleOf(2384, 3370) * 3370).toBeCloseTo(4500)
  })
})

describe('reading pages', () => {
  test('is shared among readers and comes back in the order of the file', async () => {
    const seen: number[] = []
    const run = reading(() => Promise.resolve(GOOD), [4, 0, 2], undefined, (done) => void seen.push(done))
    expect((await run.found).map(({ page, turn }) => [page, turn])).toEqual([[0, 0], [2, 0], [4, 0]])
    expect([seen, run.made(), run.ended()]).toEqual([[1, 2, 3], 2, 2])
  })

  test('turns a page that lies on its side', async () => {
    const run = reading((turn) => Promise.resolve(turn === 270 ? GOOD : POOR), [0])
    expect((await run.found)[0]).toMatchObject({ turn: 270, words: [{ text: 'Bootshaus' }, {}, {}] })
  })

  test('leaves a page without text as it lies', async () => {
    const [page] = await reading(() => Promise.resolve(''), [0]).found
    expect(page).toEqual({ page: 0, turn: 0, lean: 0, words: [] })
  })

  test('keeps what was read when it is stopped', async () => {
    const stopped = new AbortController()
    let calls = 0
    const read = () => (++calls > 2 ? Promise.reject(new Error('the engine stopped')) : Promise.resolve(GOOD))
    const run = reading(read, [0, 1, 2, 3], stopped, (done) => void (done === 2 && stopped.abort()))
    expect((await run.found).length).toBe(2)
  })

  test('says when the reader breaks', async () => {
    await expect(reading(() => Promise.reject(new Error('broken')), [0]).found).rejects.toThrow('broken')
  })
})

describe('measuring how pages lean', () => {
  const measuring = (lean: (picture: ImageBitmap) => Promise<number>, stopped = new AbortController()) => {
    const start = (): Promise<Reader> => Promise.resolve({ learn: () => Promise.reject(new Error('no language is needed')), read: () => Promise.reject(new Error('nothing is read')), lean, stop: () => undefined })
    return leansOf({ pages: [2, 0, 1], readers: 1, start, picture: () => Promise.resolve({ picture, scale: 2 }), stopped: stopped.signal, onRead: () => undefined })
  }

  test('names only pages that lean, in the order of the file', async () => {
    const leans = [1.5, -2, 0]
    expect(await measuring(() => Promise.resolve(leans.shift()!))).toEqual([{ page: 0, lean: -2 }, { page: 2, lean: 1.5 }])
  })

  test('says when it breaks', async () => {
    await expect(measuring(() => Promise.reject(new Error('broken')))).rejects.toThrow('broken')
  })
})

test('only the chosen pages that are scans are touched', () => {
  const scans = [0, 2, 3].map((page) => ({ page, read: false }))
  const pages = (text: string) => chosenScans(scans, text, 5)?.map(({ page }) => page) ?? null
  expect(pages('')).toEqual([0, 2, 3])
  expect(pages('2-4')).toEqual([2, 3])
  expect(pages('2')).toEqual([])
  expect(pages('9')).toBeNull()
})
