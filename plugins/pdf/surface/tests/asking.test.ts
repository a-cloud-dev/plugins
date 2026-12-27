import { expect, test, vi } from 'vitest'
import { Store } from '../core/store.ts'
import { askGauge, askGoal, askOpening, askSplit, askSwap, colourFrom, printOrder } from '../pdf/asking.ts'
import type { Host } from '../pdf/host.ts'

type Answer = { values: Record<string, unknown>; changed: string[] } | null

function hostWith(answers: Answer[], { locale = 'en', bookmarks = [] as unknown[], frame = {} } = {}) {
  const dialog = vi.fn(async (_asked: Record<string, unknown>) => answers.shift() ?? null)
  const open = vi.fn(async (_url: string) => undefined)
  const act = vi.fn(async () => undefined)
  const split = vi.fn(async (_how: object) => [new Uint8Array([1]), new Uint8Array([2])])
  const exported = vi.fn(async (_files: readonly { name: string }[]) => undefined)
  const held = new Store({ page: 3, habits: {}, told: null, tool: 'gauge', path: null, dialog: 'gauge', ...frame })
  const session = { store: new Store({ view: { pages: Array.from({ length: 20 }, () => ({})), bookmarks } }), act, split, refuse: vi.fn(), clear: vi.fn(), ready: vi.fn() }
  const host = { surface: { dialog, open, send: vi.fn(), theme: { locale } }, session, saving: { export: exported }, frame: held, file: { name: 'Trip.pdf' } } as unknown as Host
  return { host, dialog, open, act, split, exported, frame: held }
}

test('splitting follows the field that was filled in, also when the way was left as it is', async () => {
  const { host, split, exported } = hostWith([{ values: { way: 'every', every: 4, size: 10 }, changed: ['size'] }])
  await askSplit(host)

  expect(split).toHaveBeenCalledWith({ bytes: 10_000_000 })
  expect(exported.mock.calls[0]?.[0].map(({ name }) => name)).toEqual(['Trip 1.pdf', 'Trip 2.pdf'])
})

test('splitting at the bookmarks is offered only where there are some', async () => {
  const waysOf = async (bookmarks: unknown[]) => {
    const { host, dialog, split } = hostWith([null], { bookmarks })
    await askSplit(host)
    expect(split).not.toHaveBeenCalled()
    const { way } = dialog.mock.calls[0]?.[0].fields as { way: { options: { value: string }[] } }
    return way.options.map(({ value }) => value)
  }

  expect(await waysOf([])).toEqual(['every', 'bytes'])
  expect(await waysOf([{}])).toEqual(['every', 'bytes', 'bookmarks'])
})

test('replaced pages begin where the person says', async () => {
  const { host, act } = hostWith([{ values: { from: 3 }, changed: ['from'] }])
  const bytes = new Uint8Array([7])
  await askSwap(host, { name: 'Other.pdf', bytes }, [1, 2])

  expect(act).toHaveBeenCalledWith({ on: 'sheet', do: 'swap', pages: [1, 2], name: 'Other.pdf', from: 2 }, bytes)
})

test('the whole address is shown, and what is shown is what is opened', async () => {
  const url = `https://example.com/${'x'.repeat(5000)}/end`
  const { host, dialog, open } = hostWith([{ values: { address: url }, changed: [] }, null])
  await askOpening(host, url)
  await askOpening(host, url)

  expect(dialog.mock.calls[0]?.[0].fields).toMatchObject({ address: { kind: 'textarea', value: url } })
  expect(open).toHaveBeenCalledExactlyOnceWith(url)
})

test('a wrong address is asked for again with what was written, a page is taken when only the page was filled in', async () => {
  const writer = { tool: 'link', page: 0, box: [1, 2, 3, 4] } as const
  const { host, dialog, act } = hostWith([
    { values: { way: 'url', address: 'exmple', page: 1 }, changed: ['address'] },
    { values: { way: 'url', address: 'exmple', page: 5 }, changed: ['page'] },
  ])
  await askGoal(host, writer as never)

  const again = dialog.mock.calls[1]?.[0] as { errors: object; fields: { address: { value: string } } }
  expect(Object.keys(again.errors)).toEqual(['address'])
  expect(again.fields.address.value).toBe('exmple')
  expect(act).toHaveBeenCalledWith({ on: 'content', do: 'addLink', page: 0, area: [1, 2, 3, 4], to: { page: 4 } })
})

test('the known length sets the scale', async () => {
  const path = { page: 0, points: [[0, 0], [72, 0]], at: null, jumped: false }
  const { host, frame } = hostWith([{ values: { real: 2.54, unit: 'm' }, changed: ['real'] }], { locale: 'de', frame: { path } })
  await askGauge(host)

  expect(frame.get()).toMatchObject({ path: null, tool: 'distance', told: 'Der Maßstab ist jetzt 1 : 100.' })
})

test('printing takes the pages that were written down', () => {
  const values = { which: 'all', pages: '1-2, 5', layout: 'two' } as const

  expect(printOrder(values, ['pages'], 3, 20)).toEqual({ pages: [0, 1, 4], layout: 'two' })
  expect(printOrder(values, [], 3, 20)?.pages).toHaveLength(20)
  expect(printOrder({ ...values, which: 'this' }, ['which'], 3, 20)?.pages).toEqual([3])
  expect(printOrder({ ...values, which: 'some', pages: '99' }, ['which', 'pages'], 3, 20)).toBeNull()
})

test('any colour can be asked for, leaving changes nothing', async () => {
  const { host } = hostWith([{ values: { colour: '#12ab34' }, changed: ['colour'] }, null])

  expect([await colourFrom(host, '#000000'), await colourFrom(host, '#000000')]).toEqual(['#12ab34', null])
})
