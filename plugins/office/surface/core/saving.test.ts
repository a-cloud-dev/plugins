import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Saving } from './saving.ts'

type Message = { type: string; data?: unknown }
type Surface = ConstructorParameters<typeof Saving>[0]

const HOUR = 3_600_000
const BYTES = new Uint8Array(1)

function started(outcome: string, settled: Promise<unknown> = Promise.resolve(), took = 0, bytes = () => Promise.resolve(BYTES)) {
  const sent: Message[] = []
  let answer: (message: Message) => void = () => undefined
  const given: { name: string; size: number }[] = []
  let refusals = 0
  const surface = {
    read: () => Promise.resolve(new ArrayBuffer(7)),
    download: (name: string, blob: Blob) => {
      if (refusals-- > 0) return Promise.reject(new Error('only right after a click'))
      given.push({ name, size: blob.size })
      return Promise.resolve()
    },
    upload: () => Promise.resolve('u1'),
    onMessage: (listener: (message: Message) => void) => {
      answer = listener
      return () => undefined
    },
    send: (type: string, data?: unknown) => {
      sent.push({ type, data })
      if (type === 'save') setTimeout(() => answer({ type: 'saved', data: { outcome, version: null } }), took)
    },
  } as unknown as Surface
  const saving = new Saving(surface, { name: 'letter.docx', bytes: () => bytes(), losses: () => Promise.resolve([]), settled: () => settled }, true)
  return { saving, sent, given, refuse: () => (refusals = 1), last: () => sent.at(-1) }
}

beforeEach(() => void vi.useFakeTimers())
afterEach(() => void vi.useRealTimers())

test('an hour of typing with pauses is saved after every pause', async () => {
  const { saving, sent } = started('saved')
  for (let at = 0; at < HOUR; at += 30_000) {
    saving.changed()
    await vi.advanceTimersByTimeAsync(30_000)
  }
  expect(sent.length).toBe(120)
})

async function minute(saving: Saving): Promise<void> {
  for (let at = 0; at < 60_000; at += 250) {
    saving.changed()
    await vi.advanceTimersByTimeAsync(250)
  }
}

test('half a second after the last key the file is saved', async () => {
  const { saving, sent } = started('saved')
  saving.changed()
  await vi.advanceTimersByTimeAsync(400)
  expect(sent.length).toBe(0)
  await vi.advanceTimersByTimeAsync(150)
  expect(sent.length).toBe(1)
})

test('typing without a pause is saved every three seconds', async () => {
  const { saving, sent } = started('saved')
  await minute(saving)
  expect(sent.length).toBeGreaterThanOrEqual(18)
  expect(sent.length).toBeLessThanOrEqual(20)
})

test('a file that is slow to save takes no more than a fifth of the time', async () => {
  const { saving, sent } = started('saved', Promise.resolve(), 1000)
  await minute(saving)
  expect(sent.length).toBeGreaterThanOrEqual(9)
  expect(sent.length).toBeLessThanOrEqual(12)
})

test('leaving the tab saves at once, whatever the last save took', async () => {
  const { saving, sent } = started('saved', Promise.resolve(), 1000)
  saving.changed()
  await vi.advanceTimersByTimeAsync(1600)
  saving.changed()
  void saving.now()
  await vi.advanceTimersByTimeAsync(10)
  expect(sent.length).toBe(2)
})

test('saving right after a key waits until the key is written', async () => {
  let arrive: () => void = () => undefined
  const { saving, sent } = started('saved', new Promise<void>((done) => (arrive = done)))
  const saved = saving.now()
  saving.changed()
  arrive()
  await vi.advanceTimersByTimeAsync(10)
  await saved
  expect(sent.map(({ type }) => type)).toEqual(['save'])
  expect(saving.store.get().state).toBe('saved')
})

test('saving while a save is on its way writes what came after', async () => {
  const { saving, sent } = started('saved')
  saving.changed()
  const first = saving.now()
  await vi.advanceTimersByTimeAsync(0)
  saving.changed()
  const second = saving.now()
  await vi.advanceTimersByTimeAsync(10)
  await Promise.all([first, second])
  expect(sent.length).toBe(2)
})

test('made letters are opened after the letter itself is saved', async () => {
  const { saving, sent, last } = started('saved')
  saving.changed()
  const made = saving.made('letters', 'docx', BYTES)
  await vi.advanceTimersByTimeAsync(10)
  await made
  expect(sent.map(({ type }) => type)).toEqual(['save', 'copy'])
  expect(last()?.data).toEqual({ upload: 'u1', extension: 'docx', name: 'letter – letters' })
})

test('made letters are laid beside when the letter could not be saved', async () => {
  const { saving, last } = started('conflict')
  saving.changed()
  const made = saving.made('letters', 'docx', BYTES)
  await vi.advanceTimersByTimeAsync(10)
  await made
  expect(last()?.type).toBe('export')
})

test('a file nobody changed comes to the device as it is in the cloud', async () => {
  const { saving, given } = started('saved')
  expect(await saving.device('docx', () => Promise.resolve(BYTES))).toBeNull()
  saving.changed()
  await saving.device('docx', () => Promise.resolve(BYTES))
  await saving.device('pdf', () => Promise.resolve(BYTES))
  expect(given).toEqual([
    { name: 'letter.docx', size: 7 },
    { name: 'letter.docx', size: 1 },
    { name: 'letter.pdf', size: 1 },
  ])
})

test('a file that took too long to write waits for one more click', async () => {
  const { saving, given, refuse } = started('saved')
  refuse()
  const give = await saving.device('pdf', () => Promise.resolve(BYTES))
  expect(given).toEqual([])
  await give?.()
  expect(given).toEqual([{ name: 'letter.pdf', size: 1 }])
})

test('what is written alone is unsaved until the file is stored, what is sent to a room only until it is there', async () => {
  const { saving } = started('saved')
  expect(saving.unsaved).toBe(false)
  saving.written()
  expect(saving.unsaved).toBe(true)
  await vi.advanceTimersByTimeAsync(2000)
  expect(saving.unsaved).toBe(false)

  saving.live = { on: true, parting: null, save: () => Promise.resolve('saved'), relock: async () => 'saved', outside: () => undefined }
  saving.written()
  const early = saving.sending()
  saving.written()
  early()
  expect(saving.unsaved).toBe(true)
  saving.sending()()
  expect(saving.unsaved).toBe(false)
  expect(saving.store.get().state).toBe('changed')
  saving.changed()
  expect(saving.unsaved).toBe(false)
})

test('a file one may no longer reach is not tried again, what was typed can still be put on the device', async () => {
  const { saving, sent, given, last } = started('gone')
  saving.changed()
  await vi.advanceTimersByTimeAsync(5000)
  saving.changed()
  await vi.advanceTimersByTimeAsync(HOUR)
  expect(sent.length).toBe(1)
  expect(saving.store.get().state).toBe('gone')
  expect(saving.unsaved).toBe(true)
  await saving.copy()
  expect(last()?.type).toBe('save')
  expect(given).toEqual([{ name: 'letter.docx', size: 1 }])
})

test('who loses the access with nothing left unsaved is not asked about leaving', async () => {
  const { saving, sent } = started('saved')
  saving.live = { on: true, parting: null, save: () => Promise.resolve('saved'), relock: async () => 'saved', outside: () => undefined }
  saving.written()
  saving.sending()()
  saving.close()
  await vi.advanceTimersByTimeAsync(HOUR)
  expect(saving.unsaved).toBe(false)
  expect(sent).toEqual([])
  saving.written()
  expect(saving.unsaved).toBe(true)
})

test('after a refused save writing on does not ask again with every key', async () => {
  const { saving, sent } = started('failed')
  saving.changed()
  await vi.advanceTimersByTimeAsync(2000)
  for (let key = 0; key < 26; key += 1) {
    saving.changed()
    await vi.advanceTimersByTimeAsync(500)
  }
  expect(sent.length).toBe(1)
  expect(saving.store.get().state).toBe('failed')
  await vi.advanceTimersByTimeAsync(3000)
  expect(sent.length).toBe(2)
})

test('without a connection the file says so instead of saving on and on, and is saved as soon as it is back', async () => {
  const { saving, sent } = started('failed')
  saving.changed()
  await vi.advanceTimersByTimeAsync(2000)
  saving.cut(true)
  expect(saving.shown).toBe('offline')
  saving.cut(false)
  await vi.advanceTimersByTimeAsync(10)
  expect(sent.filter(({ type }) => type === 'save').length).toBe(2)
  expect(saving.shown).toBe('failed')
})

test('a lost connection says nothing while nothing waits, and hides nothing worse', () => {
  const { saving } = started('saved')
  saving.cut(true)
  expect(saving.shown).toBe('saved')
  saving.clash()
  expect(saving.shown).toBe('conflict')
})

test('a half-typed cell is unsaved, also in a room where everything else has arrived', () => {
  const { saving } = started('saved')
  saving.live = { on: true, parting: null, save: () => Promise.resolve('saved'), relock: async () => 'saved', outside: () => undefined }
  saving.half(true)
  expect(saving.unsaved).toBe(true)
  expect(saving.store.get().state).toBe('saved')
  saving.half(false)
  expect(saving.unsaved).toBe(false)
})

const BROKEN = () => Promise.reject(new Error('the engine broke'))

test.each([
  ['the password is not taken', true, false],
  ['the file cannot be written', false, true],
])('alone in the file: when %s, the old password comes back and saving goes on', async (_, noSet, noBytes) => {
  let isBroken = false
  const { saving, sent } = started('saved', undefined, 0, () => (isBroken ? BROKEN() : Promise.resolve(BYTES)))
  let backs = 0
  const set = async () => {
    isBroken = noBytes
    if (noSet) await BROKEN()
  }
  const done = saving.relock(set, async () => void (isBroken = false, backs += 1))
  await vi.advanceTimersByTimeAsync(100)
  expect(await done).toBe('failed')
  expect(backs).toBe(1)
  expect(saving.store.get().state).toBe('saved')
  saving.changed()
  await vi.advanceTimersByTimeAsync(5000)
  await saving.now()
  expect(sent.filter(({ type }) => type === 'save').length).toBe(1)
  expect(saving.store.get().state).toBe('saved')
})

test('alone in the file: an engine that cannot go back to the old password saves nothing more and the file is opened again', async () => {
  const { saving, sent } = started('saved')
  let opened = 0
  saving.onStuck = () => void (opened += 1)
  const done = saving.relock(BROKEN, BROKEN)
  await vi.advanceTimersByTimeAsync(100)
  expect(await done).toBe('failed')
  saving.changed()
  await vi.advanceTimersByTimeAsync(60_000)
  expect(opened).toBe(1)
  expect(sent.filter(({ type }) => type === 'save').length).toBe(0)
})

test('in a shared file: an engine that cannot go back to the old password saves nothing more either', async () => {
  const { saving, sent } = started('saved')
  let opened = 0
  saving.onStuck = () => void (opened += 1)
  saving.live = { on: false, parting: null, save: async () => 'off', relock: async () => (saving.changed(), 'stuck'), outside: () => undefined }
  const done = saving.relock(BROKEN, BROKEN)
  await vi.advanceTimersByTimeAsync(60_000)
  expect(await done).toBe('failed')
  expect(opened).toBe(1)
  expect(sent.filter(({ type }) => type === 'save').length).toBe(0)
})
