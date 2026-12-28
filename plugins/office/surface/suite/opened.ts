import type { SurfaceArea } from '@a-cloud/ui/surface'
import { useCallback, useEffect, useRef, useState } from 'react'
import { Engine, EngineError } from '../../../../kit/shared/surface/engine.ts'
import type { OpenFile } from '../core/file.ts'
import type { Loss } from '../core/keeping.ts'
import { Saving } from '../core/saving.ts'
import type { BaseView, Order, Request, Session } from '../core/session.ts'
import type { Step } from '../ui/Opening.tsx'
import { joined, type Joined } from './joined.ts'
import { stood } from './standing.ts'

export type Start<S extends Session> = { engine: string; session: new (engine: Engine, requested: (request: Request) => void) => S; stand: (session: S, own: unknown) => Promise<unknown> }
export type Opened<S extends Session> = { session: S; saving: Saving; live: Joined | null; turn: number }

type Held<S extends Session> = { step: Step; reason: string | null; opened: Opened<S> | null }

const PASSWORD = /password/i
const WRONG = /wrong|incorrect/i
const CHECK_MS = 700

const PARTS = ['wasm', 'rest.wasm']

export function useOpened<S extends Session>(start: Start<S>, surface: SurfaceArea<OpenFile>, file: OpenFile, requests: { current: (request: Request) => void }, orders: () => readonly Order[]) {
  const [held, setHeld] = useState<Held<S>>({ step: 'loading', reason: null, opened: null })
  const bytes = useRef<ArrayBuffer | null>(null)
  const turn = useRef(0)
  const joining = useRef<Joined | null>(null)
  const unreached = () => setHeld({ step: 'unreached', reason: null, opened: null })
  const kept = async (session: S, name: string) => {
    const content = await session.engine.call<Uint8Array<ArrayBuffer>>('save', name)
    if (name === file.name) bytes.current = content.buffer
    return content
  }
  const lost = async (first: Engine, before: ArrayBuffer, password?: string) => {
    let second: Engine | null = null
    try {
      await first.call('whole')
      second = await Engine.start(start.engine, surface.assets, () => undefined, PARTS)
      return await second.call<Loss[]>('losses', file.name, new Uint8Array(before), password)
    } catch (cause) {
      return cause instanceof EngineError && cause.crashed ? [] : null
    } finally {
      second?.stop()
    }
  }
  const again = () => load()
  const begin = useCallback(() => {
    const running = { crashed: () => undefined as void }
    return { running, engine: Engine.start(start.engine, surface.assets, () => running.crashed(), PARTS) }
  }, [start, surface])
  const open = useCallback(
    async (password?: string, { running, engine: starting } = begin()) => {
      const engine = await starting
      const session = new start.session(engine, (request) => requests.current(request))
      setHeld({ step: 'reading', reason: null, opened: null })
      const before = bytes.current ?? new ArrayBuffer(0)
      try {
        await session.open(file.name, before.slice(0), password, orders())
        if (turn.current === 0) await stood(session, file.at, start.stand)
      } catch (cause) {
        engine.stop()
        const reason = cause instanceof Error ? cause.message : String(cause)
        if (PASSWORD.test(reason)) return setHeld({ step: 'password', reason: WRONG.test(reason) && password ? 'wrong' : null, opened: null })
        return setHeld({ step: 'failed', reason, opened: null })
      }
      const saving = new Saving(surface, { name: file.name, bytes: (name) => kept(session, name), losses: () => lost(engine, before, password), settled: () => session.settled() }, file.writable)
      const editsOf = ({ edits, revision }: BaseView) => edits ?? revision
      session.onHalf = (isHalf) => saving.half(isHalf)
      const reopen = () => (engine.stop(), again())
      saving.onStuck = reopen
      const live = await joined({ surface, session, saving, file, onLocked: reopen })
      joining.current = live
      running.crashed = () => (live ? (live.live.stop(), again()) : void open(session.lock.get().word ?? undefined).catch(unreached))
      let edits = editsOf(session.store.get().view)
      session.onView((view) => {
        const now = editsOf(view)
        if (now === edits) return
        edits = now
        if (session.isRead) return
        saving.written()
        live?.live.changed()
      })
      live?.start()
      setTimeout(() => void (file.writable ? saving.check() : engine.call('whole')).catch(() => undefined), CHECK_MS)
      turn.current += 1
      setHeld({ step: 'reading', reason: null, opened: { session, saving, live, turn: turn.current } })
    },
    [start, surface, file.name, file.writable, file.at, requests, begin, orders],
  )
  const load = useCallback(() => {
    joining.current?.live.stop()
    setHeld({ step: 'loading', reason: null, opened: null })
    const first = begin()
    first.engine.catch(() => undefined)
    surface
      .read('content')
      .then((content) => {
        bytes.current = content
        return open(undefined, first)
      })
      .catch(unreached)
  }, [begin, open, surface])
  useEffect(load, [])
  return { ...held, again: load, tryPassword: (password: string) => void open(password).catch(unreached) }
}
