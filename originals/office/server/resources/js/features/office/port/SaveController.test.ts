import { describe, expect, test } from 'vitest'
import { SaveController } from './SaveController'
import { DEFAULT_CHECKPOINT_SECONDS, SAVE_TIMING, type OfficePort, type SaveOutcome, type SaveRequest, type Scheduler } from './types'

function fakeClock() {
  let now = 0
  const queue: { at: number; run: () => void }[] = []
  const scheduler: Scheduler = {
    now: () => now,
    later: (run, ms) => {
      const entry = { at: now + ms, run }
      queue.push(entry)
      return () => {
        const index = queue.indexOf(entry)
        if (index >= 0) queue.splice(index, 1)
      }
    },
  }
  const advance = async (ms: number) => {
    now += ms
    for (const entry of queue.filter((item) => item.at <= now)) {
      queue.splice(queue.indexOf(entry), 1)
      entry.run()
    }
    await Promise.resolve()
    await Promise.resolve()
  }
  return { scheduler, advance }
}

function fakePort(outcomes: SaveOutcome[]) {
  const sent: SaveRequest<string>[] = []
  const port: OfficePort<string, string> = {
    loadModel: async () => 'model',
    save: async (request) => {
      sent.push(request)
      return outcomes.shift() ?? { kind: 'saved', revision: `r${sent.length}` }
    },
  }
  return { port, sent }
}

const make = (port: OfficePort<string, string>, scheduler: Scheduler) =>
  new SaveController<string, string>({ port, revision: 'r0', scheduler, merge: (earlier, later) => `${earlier}${later}`, checkpointSeconds: DEFAULT_CHECKPOINT_SECONDS })

describe('SaveController', () => {
  test('saves after the debounce and marks the first save as a checkpoint', async () => {
    const clock = fakeClock()
    const { port, sent } = fakePort([])
    const controller = make(port, clock.scheduler)
    controller.change('a')
    expect(controller.getStatus().kind).toBe('dirty')
    await clock.advance(SAVE_TIMING.debounceMs)
    expect(sent).toEqual([{ revision: 'r0', change: 'a', isCheckpoint: true }])
    expect(controller.getStatus().kind).toBe('saved')
    expect(controller.currentRevision()).toBe('r1')
  })

  test('later saves replace the running version until ten minutes passed', async () => {
    const clock = fakeClock()
    const { port, sent } = fakePort([])
    const controller = make(port, clock.scheduler)
    controller.change('a')
    await clock.advance(SAVE_TIMING.debounceMs)
    controller.change('b')
    await clock.advance(SAVE_TIMING.debounceMs)
    await clock.advance(DEFAULT_CHECKPOINT_SECONDS * 1000)
    controller.change('c')
    await clock.advance(SAVE_TIMING.debounceMs)
    expect(sent.map((request) => request.isCheckpoint)).toEqual([true, false, true])
  })

  test('flush saves at once as a checkpoint', async () => {
    const clock = fakeClock()
    const { port, sent } = fakePort([])
    const controller = make(port, clock.scheduler)
    controller.change('a')
    await clock.advance(SAVE_TIMING.debounceMs)
    controller.change('b')
    controller.flush()
    await clock.advance(0)
    expect(sent).toHaveLength(2)
    expect(sent[1]?.isCheckpoint).toBe(true)
  })

  test('a failure shows retrying and tries again with the same text', async () => {
    const clock = fakeClock()
    const { port, sent } = fakePort([{ kind: 'failed' }])
    const controller = make(port, clock.scheduler)
    controller.change('a')
    await clock.advance(SAVE_TIMING.debounceMs)
    expect(controller.getStatus()).toEqual({ kind: 'retrying', attempt: 1 })
    await clock.advance(SAVE_TIMING.retryBaseMs)
    expect(sent.map((request) => request.change)).toEqual(['a', 'a'])
    expect(controller.getStatus().kind).toBe('saved')
  })

  test('navigation can stop waiting when saving starts retrying', async () => {
    const clock = fakeClock()
    const { port } = fakePort([{ kind: 'failed' }])
    const controller = make(port, clock.scheduler)
    controller.change('a')
    const settled = controller.whenSettled({ stopOnRetrying: true })
    await clock.advance(SAVE_TIMING.debounceMs)
    expect(await settled).toEqual({ kind: 'retrying', attempt: 1 })
    expect(await controller.whenSettled({ stopOnRetrying: true })).toEqual({ kind: 'retrying', attempt: 1 })
    expect(controller.unsaved()).toBe('a')
  })

  test('a conflict keeps the unsaved text and stops saving', async () => {
    const clock = fakeClock()
    const { port, sent } = fakePort([{ kind: 'conflict' }])
    const controller = make(port, clock.scheduler)
    controller.change('mine')
    await clock.advance(SAVE_TIMING.debounceMs)
    expect(controller.getStatus().kind).toBe('conflict')
    controller.change('mine more')
    await clock.advance(SAVE_TIMING.debounceMs * 4)
    expect(sent).toHaveLength(1)
    expect(controller.unsaved()).toBe('minemine more')
  })

  test('text typed while saving is saved afterwards', async () => {
    const clock = fakeClock()
    const { port, sent } = fakePort([])
    const controller = make(port, clock.scheduler)
    controller.change('a')
    await clock.advance(SAVE_TIMING.debounceMs)
    controller.change('b')
    await clock.advance(SAVE_TIMING.debounceMs)
    expect(sent.map((request) => request.change)).toEqual(['a', 'b'])
    expect(controller.unsaved()).toBeNull()
  })
})
