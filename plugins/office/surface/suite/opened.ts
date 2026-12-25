import type { SurfaceArea } from '@a-cloud/ui/surface'
import { useCallback, useEffect, useRef, useState } from 'react'
import { Engine, EngineError } from '../core/engine.ts'
import type { OpenFile } from '../core/file.ts'
import type { Loss } from '../core/keeping.ts'
import { Saving } from '../core/saving.ts'
import type { BaseView, Request, Session } from '../core/session.ts'
import type { Step } from '../ui/Opening.tsx'
import { joined, type Joined } from './joined.ts'
import { stood } from './standing.ts'

export type Start<S extends Session> = { engine: string; session: new (engine: Engine, requested: (request: Request) => void) => S; stand: (session: S, own: unknown) => Promise<unknown> }
export type Opened<S extends Session> = { session: S; saving: Saving; live: Joined | null; turn: number }

type Held<S extends Session> = { step: Step; reason: string | null; opened: Opened<S> | null }

const PASSWORD = /password/i
const WRONG = /wrong|incorrect/i
const CHECK_MS = 700

export function useOpened<S extends Session>(start: Start<S>, surface: SurfaceArea<OpenFile>, file: OpenFile, requests: { current: (request: Request) => void }, prepare?: (session: S) => Promise<void>) {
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
  const lost = (session: S) => session.engine.call<Loss[]>('losses', file.name).catch((cause: unknown) => (cause instanceof EngineError && cause.crashed ? [] : null))
  const again = () => load()
  const begin = useCallback(() => {
    const running = { crashed: () => undefined as void }
    return { running, engine: Engine.start(start.engine, surface.assets, () => running.crashed()) }
  }, [start, surface])
  const open = useCallback(
    async (password?: string, { running, engine: starting } = begin()) => {
      const engine = await starting
      const session = new start.session(engine, (request) => requests.current(request))
      setHeld({ step: 'reading', reason: null, opened: null })
      try {
        await session.open(file.name, (bytes.current ?? new ArrayBuffer(0)).slice(0), password)
        await prepare?.(session)
        if (turn.current === 0) await stood(session, file.at, start.stand)
      } catch (cause) {
        engine.stop()
        const reason = cause instanceof Error ? cause.message : String(cause)
        if (PASSWORD.test(reason)) return setHeld({ step: 'password', reason: WRONG.test(reason) && password ? 'wrong' : null, opened: null })
        return setHeld({ step: 'failed', reason, opened: null })
      }
      const saving = new Saving(surface, { name: file.name, bytes: (name) => kept(session, name), losses: () => lost(session), settled: () => session.settled() }, file.writable)
      const editsOf = ({ edits, revision }: BaseView) => edits ?? revision
      const live = await joined({ surface, session, saving, file })
      joining.current = live
      running.crashed = () => (live ? (live.live.stop(), again()) : void open(password).catch(unreached))
      let before = editsOf(session.store.get().view)
      session.onView((view) => {
        const now = editsOf(view)
        if (now === before) return
        before = now
        if (session.isRead) return
        saving.written()
        live?.live.changed()
      })
      live?.start()
      setTimeout(() => {
        void engine.call('whole').catch(() => undefined)
        void saving.check()
      }, CHECK_MS)
      turn.current += 1
      setHeld({ step: 'reading', reason: null, opened: { session, saving, live, turn: turn.current } })
    },
    [start, surface, file.name, file.writable, file.at, requests, begin, prepare],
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
