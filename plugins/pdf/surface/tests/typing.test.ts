import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Draft, Drafts } from '../core/drafts.ts'

beforeEach(() => void vi.useFakeTimers())
afterEach(() => void vi.useRealTimers())

function typing(keep: (words: string, isTyping?: boolean) => unknown = () => undefined) {
  const drafts = new Drafts()
  const kept = vi.fn(keep)
  const draft = new Draft(drafts, '', kept, true)
  const leave = drafts.hold(draft)
  return { drafts, draft, kept, leave }
}

test('words are kept a short pause after the last key, while the cursor stays', async () => {
  const { drafts, draft, kept } = typing()
  draft.write('Lind')
  await vi.advanceTimersByTimeAsync(400)
  draft.write('Lindholm')
  await vi.advanceTimersByTimeAsync(400)
  expect([kept.mock.calls, drafts.store.get().open]).toEqual([[], true])

  await vi.advanceTimersByTimeAsync(200)

  expect(kept.mock.calls).toEqual([['Lindholm', true]])
  expect(drafts.store.get().open).toBe(false)
})

test('typing without a pause is kept every three seconds', async () => {
  const { draft, kept } = typing()
  for (let at = 0; at < 60_000; at += 250) {
    draft.write(String(at))
    await vi.advanceTimersByTimeAsync(250)
  }

  expect(kept.mock.calls.length).toBeGreaterThanOrEqual(18)
  expect(kept.mock.calls.length).toBeLessThanOrEqual(21)
})

test('a half value that is refused is not lost: it stays, and closing asks', async () => {
  const { drafts, draft, kept } = typing((words) => words !== '12.')
  draft.write('12.')
  await vi.advanceTimersByTimeAsync(10_000)
  expect([kept.mock.calls.length, draft.text, drafts.store.get().open]).toEqual([1, '12.', true])

  draft.write('12.5')
  await vi.advanceTimersByTimeAsync(600)

  expect(kept).toHaveBeenLastCalledWith('12.5', true)
  expect(drafts.store.get().open).toBe(false)
})

test('the next words wait until the last ones are written', async () => {
  const free: (() => void)[] = []
  const { draft, kept } = typing(() => new Promise<void>((resolve) => free.push(resolve)))
  draft.write('one')
  await vi.advanceTimersByTimeAsync(600)
  draft.write('one two')
  const done = draft.finish()
  await vi.advanceTimersByTimeAsync(1000)
  expect(kept.mock.calls).toEqual([['one', true]])

  free[0]?.()
  await vi.advanceTimersByTimeAsync(1)
  free[1]?.()
  await done

  expect(kept.mock.calls).toEqual([['one', true], ['one two', false]])
})

test('what the file makes of the own words does not replace them under the cursor', async () => {
  const { draft } = typing((words) => words.replace(/,$/, ''))
  draft.write('12,')
  expect(draft.takes('7', true)).toBe(false)
  await vi.advanceTimersByTimeAsync(600)

  expect(draft.takes('12', true)).toBe(false)
  expect(draft.takes('12', false)).toBe(true)
  expect(draft.takes('somebody else', true)).toBe(true)
})

test('changes of others are taken in while a field is being written, but wait for a text that is rebuilt', async () => {
  const { drafts, draft, kept } = typing()
  const block = new Draft(drafts, 'old', vi.fn())
  drafts.hold(block)
  const calm = vi.fn()
  draft.write('Lind')

  await drafts.quiet().then(calm)
  expect([calm.mock.calls.length, kept.mock.calls]).toEqual([1, [['Lind', true]]])
  block.write('new')
  void drafts.quiet().then(calm)
  await vi.advanceTimersByTimeAsync(5000)
  expect(calm).toHaveBeenCalledOnce()
  block.finish()
  await vi.advanceTimersByTimeAsync(1)

  expect(calm).toHaveBeenCalledTimes(2)
})

test('a field that goes away hands over its last words and asks for nothing later', async () => {
  const { draft, kept, leave } = typing()
  draft.write('Lindholm')
  leave()
  await vi.advanceTimersByTimeAsync(5000)

  expect(kept.mock.calls).toEqual([['Lindholm', false]])
})
