import { expect, test, vi } from 'vitest'
import { Store } from '../core/store.ts'
import type { Host } from '../pdf/host.ts'
import { markOrTake } from '../pdf/layers/Marks.tsx'

const parts = [{ page: 0, boxes: [[1, 2, 3, 4]] }]

function host(chosen: unknown) {
  const store = new Store({ chosen })
  const session = { store, act: vi.fn(async () => ({ changed: true })), clear: () => store.set({ chosen: null }), ready: vi.fn() }
  const frame = new Store({ tool: 'select', looks: { highlight: { color: '#ffd84d' }, underline: {} } })
  return { session, frame, all: { session, frame } as unknown as Host }
}

test('chosen text is marked at once, by key and by button', () => {
  const { session, frame, all } = host({ parts, text: 'words' })
  markOrTake(all, 'highlight')

  expect(session.act).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ do: 'mark', kind: 'highlight', parts }))
  expect(frame.get().tool).toBe('select')
})

test('without chosen text, and for every other tool, the tool is taken', () => {
  const [without, other] = [host(null), host({ parts, text: 'words' })]
  markOrTake(without.all, 'highlight')
  markOrTake(other.all, 'draw')

  expect([without.frame.get().tool, other.frame.get().tool]).toEqual(['highlight', 'draw'])
  expect([without.session.act.mock.calls.length, other.session.act.mock.calls.length]).toEqual([0, 0])
})
