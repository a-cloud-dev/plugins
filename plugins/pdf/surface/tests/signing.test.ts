import { expect, test, vi } from 'vitest'
import { Store } from '../core/store.ts'
import type { Host } from '../pdf/host.ts'
import type { Box, Order } from '../pdf/model.ts'
import { isSignedOver, signIn, signatureIn } from '../pdf/signing.ts'

const box: Box = [100, 200, 180, 44]
const drawn = { strokes: [[[0, 0], [300, 100]]] as [number, number][][], wide: 300, high: 100 }

function edges(order: Order): number[] {
  const points = (order.strokes as [number, number][][]).flat()
  const [xs, ys] = [points.map(([x]) => x), points.map(([, y]) => y)]
  return [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)]
}

test('a drawn signature fits into its field and keeps its shape', () => {
  const [left = 0, top = 0, right = 0, bottom = 0] = edges(signatureIn(drawn, 2, box, { color: '#000' }))

  expect(left >= 100 && top >= 200 && right <= 280 && bottom <= 244).toBe(true)
  expect((right - left) / (bottom - top)).toBeCloseTo(3)
  expect((top + bottom) / 2).toBeCloseTo(222)
})

test('a typed signature stands in the middle of its field, a long name smaller', () => {
  const short = signatureIn({ text: 'Ada' }, 2, box, {})
  const long = signatureIn({ text: 'Maximiliane von Hohenstein-Lindenberg' }, 2, box, {})

  expect(short).toMatchObject({ do: 'signTyped', page: 2, text: 'Ada' })
  expect((short.at as number[])[1]).toBe(222)
  expect(long.height as number).toBeLessThan(short.height as number)
})

test('signing a field places the signature at once and leaves the tool as it is', async () => {
  const act = vi.fn(async () => null)
  const frame = new Store({ signature: { text: 'Ada' }, looks: { sign: { color: '#10246b' } }, tool: 'select', signing: null, dialog: null })
  const host = { session: { act }, frame } as unknown as Host

  await signIn(host, { page: 1, box })
  expect(act).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ on: 'form', do: 'signTyped', page: 1 }))
  expect(frame.get()).toMatchObject({ tool: 'select', dialog: null, signing: null })

  frame.set({ signature: null as never })
  await signIn(host, { page: 1, box })
  expect(act).toHaveBeenCalledOnce()
  expect(frame.get()).toMatchObject({ dialog: 'signature', signing: { page: 1, box } })
})

test('a field with a signature on it asks for none', () => {
  const on = (kind: string, spot: Box, filled = true) => isSignedOver([{ page: 1, kind, box: spot, filled }] as never, 1, box)

  expect(on('Ink', [110, 205, 100, 30])).toBe(true)
  expect(on('Stamp', [110, 205, 100, 30])).toBe(true)
  expect(on('Ink', [110, 405, 100, 30])).toBe(false)
  expect(on('Highlight', [110, 205, 100, 30], false)).toBe(false)
})
