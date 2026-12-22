import { readFileSync } from 'node:fs'
import { beforeAll, describe, expect, test } from 'vitest'

const GENERATED = 'resources/js/generated/editor/document'
const CORPUS = '../crates/office/tests/corpus/docx/lo-report.docx'

type Send = (method: string, args?: unknown) => Promise<{ ok: boolean; result?: unknown; error?: string; trapped?: boolean; transfer: ArrayBuffer[] }>

async function connect(): Promise<Send> {
  const glue = await import('@/generated/editor/document/acloud_editor_wasm.js')
  const { createHandler } = await import('@/generated/editor/document/worker-handler.js')
  const handle = createHandler(glue)
  let next = 0
  const send: Send = async (method, args) => {
    next += 1
    const { response, transfer } = await handle({ id: next, method, args })
    return response.ok ? { ok: true, result: response.result, transfer } : { ok: false, error: response.error, trapped: response.trapped, transfer }
  }
  await send('init', { module: readFileSync(`${GENERATED}/acloud_editor_wasm_bg.wasm`), fontFiles: [] })
  await send('open', { kind: 'document', name: 'lo-report.docx', bytes: readFileSync(CORPUS) })
  return send
}

function field(value: unknown, key: string): unknown {
  return typeof value === 'object' && value !== null && key in value ? Object.getOwnPropertyDescriptor(value, key)?.value : undefined
}

describe('engine worker protocol', () => {
  let send: Send
  beforeAll(async () => {
    send = await connect()
  })

  test('requests are answered with their id and unknown methods fail without trapping', async () => {
    const reply = await send('nope')
    expect(reply.ok).toBe(false)
    expect(reply.trapped).toBe(false)
  })

  test('a tile response hands over its pixel buffer as a transferable', async () => {
    const reply = await send('tile', { query: { page: 0, x: 0, y: 0, w: 100, h: 100, scale: 1 } })
    expect(reply.ok).toBe(true)
    expect(reply.transfer).toHaveLength(1)
    expect(field(reply.result, 'width')).toBeGreaterThan(0)
  })

  test('per-run history gives one entry per run and a remote run clears the local stack', async () => {
    await send('setHistoryMode', { mode: 'perRun' })
    const before = field((await send('state')).result, 'undoDepth')
    for (const text of ['a', 'b', 'c']) await send('run', { command: 'text.insert', params: { text }, origin: 'local' })
    expect(field((await send('state')).result, 'undoDepth')).toBe(Number(before) + 3)
    const remote = await send('run', { command: 'text.insert', params: { text: 'r' }, origin: 'remote' })
    expect(field(remote.result, 'changed')).toBe(true)
    expect(field((await send('state')).result, 'undoDepth')).toBe(0)
  })

  test('recover reboots the module, reopens the original and replays the log', async () => {
    const words = field((await send('state')).result, 'words')
    const recovered = await send('recover')
    expect(recovered.ok).toBe(true)
    expect(field(recovered.result, 'replayed')).toBeGreaterThan(0)
    expect(field((await send('state')).result, 'words')).toBe(words)
  })

  test('anchored params carry the selection and applyCommitted maps it through concurrent operations', async () => {
    await send('recover')
    await send('setAuthor', { author: 'me' })
    const anchored = await send('anchoredParams', { params: { text: 'X' } })
    expect(field(anchored.result, '@at')).toBeDefined()
    const op = (seq: number, author: string) => ({ seq, baseSeq: 0, author, command: 'text.insert', params: anchored.result })
    const first = await send('applyCommitted', { op: op(100, 'other') })
    const second = await send('applyCommitted', { op: op(101, 'third') })
    expect(field(first.result, 'changed')).toBe(true)
    expect(field(second.result, 'changed')).toBe(true)
  })

  test('pending edits are rewound for a concurrent commit and re-applied, and a rewind with nothing pending is a no-op', async () => {
    await send('recover')
    await send('setAuthor', { author: 'me' })
    const idle = await send('rewindPending')
    expect(field(idle.result, 'changed')).toBe(false)
    const before = Number(field((await send('state')).result, 'words'))
    const anchored = await send('anchoredParams', { params: { text: 'pending words' } })
    const pending = { baseSeq: 0, author: 'me', command: 'text.insert', params: anchored.result }
    const applied = await send('applyPending', { op: pending })
    expect(field(applied.result, 'changed')).toBe(true)
    const rewound = await send('rewindPending')
    expect(field(rewound.result, 'changed')).toBe(true)
    expect(typeof field(rewound.result, 'dirtyFromPage')).toBe('number')
    expect(field((await send('state')).result, 'words')).toBe(before)
    await send('applyCommitted', { op: { seq: 200, baseSeq: 0, author: 'other', command: 'text.insert', params: anchored.result } })
    await send('applyPending', { op: pending })
    const recovered = await send('recover')
    expect(recovered.ok).toBe(true)
    await send('rewindPending')
    expect(field((await send('state')).result, 'words')).toBe(before + 1)
  })

  test('commands carry a collaboration class and autocorrect can be switched', async () => {
    const list = await send('commands')
    const classes = new Set(Array.isArray(list.result) ? list.result.map((c: unknown) => field(c, 'collab')) : [])
    expect([...classes].sort()).toEqual(['anchored', 'exclusive', 'local'])
    expect((await send('setAutocorrect', { on: false })).ok).toBe(true)
  })

  test('save returns the file bytes as a transferable', async () => {
    const reply = await send('save', { format: 'docx' })
    expect(reply.ok).toBe(true)
    expect(reply.transfer).toHaveLength(1)
  })
})
