import { describe, expect, test } from 'vitest'
import type { EngineSession } from '@/ui/editor/engine/session'
import { openCorpus, wasmBuilt } from '@/ui/editor/testing/realEngine'
import { Outbox } from './outbox'
import type { OpEvent } from './types'

type Replica = { session: EngineSession; outbox: Outbox; user: number }

async function replica(user: number): Promise<Replica> {
  const session = await openCorpus()
  await session.setAuthor(`c${user}`)
  await session.setAutocorrect(false)
  await session.run('caret.docStart', {})
  return { session, outbox: new Outbox(session, user, `c${user}`), user }
}

async function text(replicaOf: Replica): Promise<string> {
  await replicaOf.session.run('select.all', {})
  return replicaOf.session.state().selectedText
}

function sequence(log: OpEvent[], from: Replica, command: string, op: { params: unknown; id: string; baseSeq: number }): OpEvent {
  const event: OpEvent & { baseSeq: number } = { type: 'op', seq: log.length + 1, clientOpId: op.id, connection: `c${from.user}`, userId: from.user, command, params: op.params, baseSeq: op.baseSeq }
  log.push(event)
  return event
}

describe.skipIf(!wasmBuilt)('the outbox on two real replicas', () => {
  test('concurrent inserts at the same offset converge in commit order, and each author sees its own text at once', async () => {
    const a = await replica(1)
    const b = await replica(2)
    const log: OpEvent[] = []
    const opA = await a.outbox.local('text.insert', { text: 'X' })
    const opB = await b.outbox.local('text.insert', { text: 'Y' })
    if (!opA || !opB) throw new Error('local edits refused')
    expect((await text(a)).startsWith('X')).toBe(true)
    expect((await text(b)).startsWith('Y')).toBe(true)
    const first = sequence(log, a, 'text.insert', opA)
    const second = sequence(log, b, 'text.insert', opB)
    for (const target of [a, b]) {
      expect(await target.outbox.receive(first)).toBe(target === a ? 'ack' : 'applied')
      expect(await target.outbox.receive(second)).toBe(target === b ? 'ack' : 'applied')
    }
    const [seenA, seenB] = [await text(a), await text(b)]
    expect(seenA).toBe(seenB)
    expect(seenA.startsWith('XY')).toBe(true)
    expect(a.outbox.pending).toHaveLength(0)
    expect(b.outbox.pending).toHaveLength(0)
  })

  test('keeps a local edit on screen while remote ops arrive and orders it after them', async () => {
    const a = await replica(1)
    const b = await replica(2)
    const remote = await b.outbox.local('text.insert', { text: 'R' })
    const mine = await a.outbox.local('text.insert', { text: 'L' })
    if (!remote || !mine) throw new Error('local edits refused')
    const log: OpEvent[] = []
    const committed = sequence(log, b, 'text.insert', remote)
    expect(await a.outbox.receive(committed)).toBe('applied')
    expect(a.outbox.pending).toHaveLength(1)
    const seen = await text(a)
    expect(seen.startsWith('RL') || seen.startsWith('LR')).toBe(true)
    const ack = sequence(log, a, 'text.insert', mine)
    expect(await a.outbox.receive(ack)).toBe('ack')
    expect(a.outbox.pending).toHaveLength(0)
    expect(await b.outbox.receive(committed)).toBe('ack')
    expect(await b.outbox.receive(ack)).toBe('applied')
    expect(await text(b)).toBe(await text(a))
  })

  test('ignores duplicates and reports gaps', async () => {
    const a = await replica(1)
    const op = await a.outbox.local('text.insert', { text: 'Q' })
    if (!op) throw new Error('local edit refused')
    const log: OpEvent[] = []
    const event = sequence(log, a, 'text.insert', op)
    expect(await a.outbox.receive(event)).toBe('ack')
    expect(await a.outbox.receive(event)).toBe('duplicate')
    expect(await a.outbox.receive({ ...event, seq: 5 })).toBe('gap')
  })

  test('a command the engine refuses is not queued', async () => {
    const a = await replica(1)
    expect(await a.outbox.local('file.save', {})).toBeNull()
    expect(a.outbox.pending).toHaveLength(0)
  })

  test('a local edit and an incoming commit that overlap in time are applied one after the other', async () => {
    const a = await replica(1)
    const b = await replica(2)
    const remote = await b.outbox.local('text.insert', { text: 'R' })
    if (!remote) throw new Error('local edit refused')
    const log: OpEvent[] = []
    const committed = sequence(log, b, 'text.insert', remote)
    const [mine, received] = await Promise.all([a.outbox.local('text.insert', { text: 'L' }), a.outbox.receive(committed)])
    expect(mine).not.toBeNull()
    expect(received).toBe('applied')
    const seen = await text(a)
    expect(seen.includes('L') && seen.includes('R')).toBe(true)
    expect(a.outbox.pending).toHaveLength(1)
  })

  test('removes an acknowledged op from the pending list without running it again', async () => {
    const a = await replica(1)
    const before = (await text(a)).length
    const op = await a.outbox.local('text.insert', { text: 'Once' })
    if (!op) throw new Error('local edit refused')
    const log: OpEvent[] = []
    expect(await a.outbox.receive(sequence(log, a, 'text.insert', op))).toBe('ack')
    expect(a.outbox.pending).toHaveLength(0)
    expect((await text(a)).length).toBe(before + 4)
  })

  test('converges to the serial replay of the log under random interleavings', async () => {
    let seed = 7
    const random = (n: number) => {
      seed = (seed * 1103515245 + 12345) & 0x7fffffff
      return seed % n
    }
    for (let round = 0; round < 4; round += 1) {
      const replicas = [await replica(1), await replica(2), await replica(3)]
      const log: OpEvent[] = []
      const delivered = replicas.map(() => 0)
      for (let step = 0; step < 14; step += 1) {
        const at = random(replicas.length)
        const target = replicas[at]
        if (!target) continue
        if (random(3) === 0) {
          const next = log[delivered[at] ?? 0]
          if (next) {
            await target.outbox.receive(next)
            delivered[at] = (delivered[at] ?? 0) + 1
          }
        } else {
          await target.session.run(random(2) === 0 ? 'caret.docStart' : 'caret.end', {})
          const op = await target.outbox.local('text.insert', { text: 'abc'[random(3)] ?? 'a' })
          if (op) sequence(log, target, 'text.insert', op)
        }
      }
      for (const [index, target] of replicas.entries()) {
        for (let seq = delivered[index] ?? 0; seq < log.length; seq += 1) {
          const next = log[seq]
          if (next) await target.outbox.receive(next)
        }
      }
      const texts = await Promise.all(replicas.map(text))
      expect(new Set(texts).size).toBe(1)
    }
  })

  test('a selection made while an edit is pending survives the acknowledgement of that edit', async () => {
    const a = await replica(1)
    const op = await a.outbox.local('text.insert', { text: 'Keep' })
    if (!op) throw new Error('local edit refused')
    await a.session.run('select.all', {})
    const log: OpEvent[] = []
    expect(await a.outbox.receive(sequence(log, a, 'text.insert', op))).toBe('ack')
    expect(a.session.state().selectedText.length).toBeGreaterThan(20)
  })
})
