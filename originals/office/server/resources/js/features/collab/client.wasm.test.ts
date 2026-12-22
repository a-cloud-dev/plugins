import { describe, expect, test } from 'vitest'
import { HttpFailure } from '@/http/client'
import type { CollabEvent, CollabParticipant, SubmitOps } from '@/types/api'
import type { EngineSession } from '@/ui/editor/engine/session'
import { openCorpus, wasmBuilt } from '@/ui/editor/testing/realEngine'
import { CollabClient } from './client'
import { collabRoute } from './route'
import type { LockState, Timers, Transport } from './types'

class Clock implements Timers {
  jobs: { run: () => void }[] = []
  later = (run: () => void) => {
    const job = { run }
    this.jobs.push(job)
    return () => {
      this.jobs = this.jobs.filter((entry) => entry !== job)
    }
  }
  fire(): void {
    const due = this.jobs
    this.jobs = []
    for (const job of due) job.run()
  }
}

const immediate: Timers = { later: (run, ms) => { const id = setTimeout(run, Math.min(ms, 5)); return () => clearTimeout(id) } }

type Entry = Extract<CollabEvent, { type: 'op' }> & { baseSeq: number }

class Server {
  log: Entry[] = []
  streams: { user: number; send: (event: CollabEvent) => void }[] = []
  count = 0
  permission: 'view' | 'edit' = 'edit'
  lockedBy: { name: string; refusals: number } | null = null
  released = 0
  online = true
  urls: string[] = []

  transport(user: number): Transport {
    return {
      open: (url, signal, onEvent) =>
        new Promise<void>((resolve, reject) => {
          if (!this.online) return reject(new HttpFailure(0, 'network', 'down'))
          this.urls.push(url)
          const since = Number(new URL(url, 'http://x').searchParams.get('since') ?? 0)
          this.count += 1
          const you: CollabParticipant = { userId: user, connection: `c${this.count}`, name: `u${user}`, color: '#000', avatar: null, permission: this.permission, focus: null }
          const stream = { user, send: onEvent }
          this.streams.push(stream)
          signal.addEventListener('abort', () => resolve())
          onEvent({ type: 'hello', epoch: 1, head: this.log.length, baseSeq: 0, permission: this.permission, you, roster: [you] })
          for (const entry of this.log.filter((candidate) => candidate.seq > since)) onEvent(entry)
        }),
      post: (_url, body) => {
        if (!this.online) return Promise.reject(new HttpFailure(0, 'network', 'down'))
        const submit: SubmitOps = JSON.parse(JSON.stringify(body))
        for (const op of submit.ops) {
          const entry: Entry = { type: 'op', seq: this.log.length + 1, clientOpId: op.clientOpId, connection: submit.connection, userId: user, command: op.command, params: op.params, baseSeq: op.baseSeq }
          this.log.push(entry)
          for (const stream of this.streams) stream.send(entry)
        }
        return Promise.resolve({})
      },
      lock: {
        acquire: async (): Promise<LockState> => {
          const holder = this.lockedBy
          if (holder && holder.refusals > 0) {
            holder.refusals -= 1
            return { held: false, by: holder.name, expiresAt: 0 }
          }
          return { held: true, expiresAt: 0 }
        },
        release: async () => {
          this.released += 1
        },
      },
    }
  }
}

async function member(server: Server, user: number, timers: Timers = immediate) {
  const session: EngineSession = await openCorpus()
  await session.setAutocorrect(false)
  await session.run('caret.docStart', {})
  const client = new CollabClient({ fileId: 1, revision: 'r', userId: user, host: session, transport: server.transport(user), timers })
  const waited: (string | null)[] = []
  session.route = collabRoute(client, (by) => waited.push(by))
  client.start()
  await expect.poll(() => client.getSnapshot().status).toBe(server.permission === 'view' ? 'view' : 'live')
  return { session, client, waited }
}

async function whole(session: EngineSession): Promise<string> {
  await session.run('select.all', {})
  return session.state().selectedText
}

describe.skipIf(!wasmBuilt)('the collaboration client on real engines', () => {
  test('converges two clients through the server', async () => {
    const server = new Server()
    const a = await member(server, 1)
    const b = await member(server, 2)
    await a.session.run('text.insert', { text: 'X' })
    await b.session.run('text.insert', { text: 'Y' })
    await expect.poll(() => server.log.length).toBe(2)
    await expect.poll(async () => (await whole(a.session)) === (await whole(b.session)) && a.client.getSnapshot().pending + b.client.getSnapshot().pending === 0).toBe(true)
    const text = await whole(a.session)
    expect(text.slice(0, 2)).toMatch(/^(XY|YX)$/)
    expect(a.client.getSnapshot().head).toBe(2)
    a.client.stop()
    b.client.stop()
  })

  test('an exclusive command waits while somebody else holds the lock, then runs and releases', async () => {
    const server = new Server()
    server.lockedBy = { name: 'Bea', refusals: 2 }
    const a = await member(server, 1)
    const done = await a.client.submitExclusive('text.insert', { text: 'Z' }, (by) => a.waited.push(by))
    expect(done).toBe(true)
    expect(a.waited.filter((by) => by === 'Bea')).toHaveLength(2)
    expect(server.released).toBe(1)
    expect(server.log).toHaveLength(1)
    a.client.stop()
  })

  test('a viewer cannot submit', async () => {
    const server = new Server()
    server.permission = 'view'
    const a = await member(server, 1)
    expect(await a.client.submit('text.insert', { text: 'no' })).toBe(false)
    expect(server.log).toHaveLength(0)
    a.client.stop()
  })

  test('keeps changes while offline and sends them after reconnecting with since', async () => {
    const server = new Server()
    const clock = new Clock()
    const a = await member(server, 1, clock)
    server.online = false
    await a.session.run('text.insert', { text: 'x' })
    await a.session.run('text.insert', { text: 'y' })
    await a.session.settled()
    expect(server.log).toHaveLength(0)
    expect(a.client.getSnapshot().pending).toBe(2)
    server.online = true
    clock.fire()
    await expect.poll(() => server.log.length).toBe(2)
    await expect.poll(() => a.client.getSnapshot().pending).toBe(0)
    expect(server.log.map((op) => op.command)).toEqual(['text.insert', 'text.insert'])
    a.client.stop()
  })

  test('rebasing after a save of one own reconnects on the saved revision and an edit made meanwhile is sent exactly once', async () => {
    const server = new Server()
    const a = await member(server, 1)
    a.client.rebase('r2')
    await a.session.run('text.insert', { text: 'Q' })
    await expect.poll(() => server.log.length).toBe(1)
    await expect.poll(() => a.client.getSnapshot().pending).toBe(0)
    expect(server.urls.at(-1)).toContain('revision=r2')
    expect(a.client.getSnapshot().status).toBe('live')
    expect(server.log).toHaveLength(1)
    a.client.stop()
  })

  test('refuses edits when the role is view and shows revocation', async () => {
    const server = new Server()
    const a = await member(server, 1)
    const stream = server.streams[0]
    if (!stream) throw new Error('no stream')
    stream.send({ type: 'role', permission: 'view' })
    await expect.poll(() => a.client.getSnapshot().status).toBe('view')
    expect(await a.client.submit('text.insert', { text: 'no' })).toBe(false)
    stream.send({ type: 'revoked' })
    await expect.poll(() => a.client.getSnapshot().status).toBe('revoked')
    a.client.stop()
  })

  test('reports a reset and stops reconnecting', async () => {
    const server = new Server()
    const clock = new Clock()
    const a = await member(server, 1, clock)
    const stream = server.streams[0]
    if (!stream) throw new Error('no stream')
    stream.send({ type: 'reset', epoch: 2, reason: 'external_write' })
    await expect.poll(() => a.client.getSnapshot().status).toBe('reset')
    expect(await a.client.submit('text.insert', { text: 'z' })).toBe(false)
    expect(clock.jobs.filter((job) => job.run.toString().includes('connect'))).toHaveLength(0)
    a.client.stop()
  })
})
