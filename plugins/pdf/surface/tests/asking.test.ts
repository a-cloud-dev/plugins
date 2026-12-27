import { expect, test, vi } from 'vitest'
import { Store } from '../core/store.ts'
import { askGauge, askGoal, askOpening, askPrinting, askSplit, askSwap, colourFrom, printOrder } from '../pdf/asking.ts'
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

const at = (page: number) => ({ to: { page, y: 0 } })

type Shown = { when?: { field: string; is: string } }

const shownFor = (asked: Record<string, unknown> | undefined) =>
  Object.fromEntries(Object.entries(asked?.fields as Record<string, Shown>).flatMap(([name, { when }]) => (when ? [[name, `${when.field} ${when.is}`]] : [])))

test('each way of splitting asks only for what it needs and splits by that', async () => {
  const { host, dialog, split, exported } = hostWith([
    { values: { way: 'every', every: 4 }, changed: ['every'] },
    { values: { way: 'bytes', size: 10 }, changed: ['way', 'size'] },
    { values: { way: 'bookmarks' }, changed: ['way'] },
  ], { bookmarks: [at(0), at(12), { to: { url: 'https://example.com' } }, at(4), at(12)] })
  await askSplit(host)
  await askSplit(host)
  await askSplit(host)

  expect(shownFor(dialog.mock.calls[0]?.[0])).toEqual({ every: 'way every', size: 'way bytes' })
  expect(split.mock.calls).toEqual([[{ every: 4 }], [{ bytes: 10_000_000 }], [{ before: [4, 12] }]])
  expect(exported.mock.calls[0]?.[0].map(({ name }) => name)).toEqual(['Trip 1.pdf', 'Trip 2.pdf'])
})

test('splitting at the bookmarks is offered only where one leads past the first page', async () => {
  const waysOf = async (bookmarks: unknown[]) => {
    const { host, dialog, split } = hostWith([null], { bookmarks })
    await askSplit(host)
    expect(split).not.toHaveBeenCalled()
    const { way } = dialog.mock.calls[0]?.[0].fields as { way: { options: { value: string }[] } }
    return way.options.map(({ value }) => value)
  }

  expect(await waysOf([])).toEqual(['every', 'bytes'])
  expect(await waysOf([at(0)])).toEqual(['every', 'bytes'])
  expect(await waysOf([at(0), at(3)])).toEqual(['every', 'bytes', 'bookmarks'])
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

test('a wrong address is asked for again with what was written, a page asks for no address', async () => {
  const writer = { tool: 'link', page: 0, box: [1, 2, 3, 4] } as const
  const { host, dialog, act } = hostWith([
    { values: { way: 'url', address: 'exmple' }, changed: ['address'] },
    { values: { way: 'page', page: 5 }, changed: ['way', 'page'] },
  ])
  await askGoal(host, writer as never)

  const again = dialog.mock.calls[1]?.[0] as { errors: object; fields: { address: { value: string } } }
  expect(shownFor(again)).toEqual({ address: 'way url', page: 'way page' })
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

test('a link that is there opens the dialog with its own goal', async () => {
  const link = { page: 2, index: 0, boxes: [], to: { page: 6, y: 0 } }
  const { host, dialog, act } = hostWith([{ values: { way: 'page', page: 7 }, changed: [] }])
  await askGoal(host, { tool: 'link', page: 2, box: [1, 2, 3, 4], link } as never)

  expect(dialog.mock.calls[0]?.[0].fields).toMatchObject({ way: { value: 'page' }, page: { value: 7 } })
  expect(act).toHaveBeenCalledWith({ on: 'content', do: 'changeLink', page: 2, index: 0, to: { page: 6 } })
})

test('printing takes all pages, this one or those that were written down', () => {
  expect(printOrder({ which: 'some', pages: '1-2, 5', layout: 'two' }, 3, 20)).toEqual({ pages: [0, 1, 4], layout: 'two' })
  expect(printOrder({ which: 'all', layout: 'two' }, 3, 20)?.pages).toHaveLength(20)
  expect(printOrder({ which: 'this', layout: 'two' }, 3, 20)?.pages).toEqual([3])
  expect(printOrder({ which: 'some', pages: '99', layout: 'two' }, 3, 20)).toBeNull()
})

test('printing asks for the pages only when some are chosen, and again when they do not exist', async () => {
  const { host, dialog } = hostWith([{ values: { which: 'some', pages: '99', layout: 'four' }, changed: ['which', 'pages', 'layout'] }, null])
  await askPrinting(host)

  const again = dialog.mock.calls[1]?.[0]
  expect(shownFor(again)).toEqual({ pages: 'which some' })
  expect(Object.keys(again?.errors ?? {})).toEqual(['pages'])
  expect(again?.fields).toMatchObject({ which: { value: 'some' }, pages: { value: '99' }, layout: { value: 'four' } })
})

test('any colour can be asked for, leaving changes nothing', async () => {
  const { host } = hostWith([{ values: { colour: '#12ab34' }, changed: ['colour'] }, null])

  expect([await colourFrom(host, '#000000'), await colourFrom(host, '#000000')]).toEqual(['#12ab34', null])
})
