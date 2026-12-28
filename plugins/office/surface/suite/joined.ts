import type { Json } from '@a-cloud/ui/protocol'
import type { OpenFile } from '../core/file.ts'
import type { Bytes, Desk, Shelf } from '../core/roles.ts'
import type { Saving } from '../core/saving.ts'
import type { Session } from '../core/session.ts'
import { Together } from '../core/together.ts'
import { tonesOf } from '../ui/tones.ts'
import { asking } from './asking.ts'
import type { Area } from './app.ts'
import { renewed } from './renewed.ts'
import { placeOf } from './standing.ts'

export type Joined = { live: Together; start: () => void }

const LOCKED = [0xd0, 0xcf, 0x11, 0xe0]
const SHARED = /\.(docx|xlsx|pptx)$/i
const REST_MS = 120
const JOINING_MS = 2500

type Held = { surface: Area; session: Session; saving: Saving; file: OpenFile; onLocked: () => void }

function deskOf(session: Session, saving: Saving, name: string): Desk {
  let sent: () => void = () => undefined
  return {
    run: async (id, params) => {
      if (id === 'room.take' && !params?.['own']) return session.exact(id, params)
      if (id === 'room.mine') sent = saving.sending()
      const { value } = await session.engine.call<{ value: unknown }>('run', id, JSON.stringify(params ?? {}))
      if (id === 'room.take' || (id === 'room.mine' && !value)) sent()
      return value
    },
    agreed: (sent) => session.engine.call<Bytes>('agreed', name, sent),
    renew: async (bytes, alone) => {
      const { value: mine } = await session.engine.call<{ value: unknown }>('run', 'room.mine', '{}')
      await session.engine.call('renew', name, bytes.slice(), alone)
      if (LOCKED.some((sign, at) => bytes[at] !== sign)) session.lock.set({ word: null })
      await (mine ? session.fresh() : session.reread())
    },
  }
}

function shelfOf({ surface, session, saving }: Omit<Held, 'onLocked'>): Shelf {
  const ask = asking(surface)
  return {
    store: (bytes, version) => saving.put(bytes, version),
    now: () => ask('now'),
    fresh: async () => {
      const version = await ask('fresh', await placeOf(session))
      return { version, bytes: new Uint8Array(await surface.read('content')) }
    },
    known: (version) => surface.send('version', version),
  }
}

const named = (): string => Array.from(crypto.getRandomValues(new Uint32Array(4)), (part) => part.toString(36)).join('')

function follow(session: Session, live: Together): void {
  let timer: ReturnType<typeof setTimeout> | null = null
  let last: readonly unknown[] = []
  const look = async () => {
    timer = null
    const { others } = live.store.get()
    if (others.length === 0 && last.length === 0) return
    last = others
    const placed = await session.ask<{ own: Json; others: readonly unknown[] }>('surface.places', { others: others.map(({ at }) => at) })
    if (!placed) return
    live.roster.stand(placed.own)
    const tones = tonesOf(others.map(({ id }) => id))
    session.near.set({ others: others.map(({ id, name }, at) => ({ id, name, tone: tones.get(id) ?? '', place: placed.others[at] ?? null })) })
  }
  const soon = () => void (timer ??= setTimeout(() => void look(), REST_MS))
  session.onView(soon)
  live.store.subscribe(soon)
}

const arrived = (live: Together): Promise<void> =>
  new Promise((ready) => {
    live.store.subscribe(() => live.on && ready())
    setTimeout(ready, JOINING_MS)
  })

export async function joined({ surface, session, saving, file, onLocked }: Held): Promise<Joined | null> {
  if (!SHARED.test(file.name)) return null
  await session.engine.call('run', 'room.start', '{}')
  const told = {
    onWork: () => saving.changed(),
    onClash: () => saving.clash(),
    onLocked: () => {
      const isUnsaved = saving.unsaved
      saving.clash()
      if (!isUnsaved) onLocked()
    },
    onStale: () => surface.send('reload'),
    onCut: (isCut: boolean) => saving.cut(isCut),
    onShut: (reason: string) => (reason === 'revoked' ? saving.close() : reason === 'updated' && renewed(surface, session, saving)),
  }
  const live = new Together(deskOf(session, saving, file.name), shelfOf({ surface, session, saving, file }), told, file.version, named)
  saving.joining = arrived(live)
  const start = async () => {
    await saving.check()
    if (['held', 'conflict'].includes(saving.store.get().state)) return
    saving.live = live
    follow(session, live)
    document.addEventListener('visibilitychange', () => live.roster.now())
    await live.start((handlers) => surface.live.join('file', file.file, handlers))
  }
  return { live, start: () => void start().catch(() => live.stop()) }
}
