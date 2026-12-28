import { useCallback, useEffect, useRef, useState } from 'react'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { Engine, EngineError, UNLOADED } from '../../../../kit/shared/surface/engine.ts'
import type { OpenFile } from '../core/file.ts'
import { Saving } from '../core/saving.ts'
import { Together } from '../core/together.ts'
import type { Step } from '../ui/Opening.tsx'
import { Session } from './session.ts'
import { Shelf } from './shelf.ts'

export type Opened = { session: Session; saving: Saving; live: Together }

function workOf(surface: SurfaceArea<OpenFile>, session: Session): Pick<Opened, 'saving' | 'live'> {
  let stamp = 0
  const shelf = new Shelf(surface, session, surface.data.version)
  const work = {
    name: surface.data.name,
    settled: () => session.settled(),
    content: async (whole: boolean) => {
      const saved = await session.saved(whole)
      stamp = saved.stamp
      return saved
    },
    version: () => shelf.version,
    newer: () => shelf.newer(),
    kept: (version: string) => {
      shelf.version = version
      session.kept(stamp)
      live.saved(version)
    },
  }
  const saving = new Saving(surface, work, surface.data.writable)
  const live = new Together((handlers) => surface.live.join('file', surface.data.file, handlers), () => saving.pull(), crypto.randomUUID())
  session.onChange = () => saving.changed()
  void live.start().catch(() => live.leave())
  return { saving, live }
}

const contentOf = (surface: SurfaceArea<OpenFile>): Promise<ArrayBuffer> =>
  surface.read('content').catch(() => {
    throw new EngineError(UNLOADED, false)
  })

export function useOpened(surface: SurfaceArea<OpenFile>) {
  const [opened, setOpened] = useState<Opened | null>(null)
  const [step, setStep] = useState<Step>('loading')
  const [reason, setReason] = useState<string | null>(null)
  const parts = useRef<{ engine: Engine; bytes: ArrayBuffer } | null>(null)
  const failed = useCallback((cause: unknown) => {
    const text = cause instanceof Error ? cause.message : String(cause)
    if (!text.startsWith('password_')) {
      setReason(text.replace(/^damaged: /, ''))
      return setStep('failed')
    }
    setReason(text === 'password_wrong' ? 'wrong' : null)
    setStep('password')
  }, [])
  const open = useCallback(
    async (password?: string) => {
      const held = parts.current
      if (!held) return
      const start = (name: 'view' | 'editor', crashed: () => void) => Engine.start(name, surface.assets, crashed)
      const file = { name: surface.data.name, person: surface.data.person, bytes: new Uint8Array(held.bytes) }
      const session = await Session.open(start, held.engine, file, password)
      setOpened({ session, ...workOf(surface, session) })
    },
    [surface],
  )
  useEffect(() => {
    let gone = false
    const begin = async () => {
      const [engine, bytes] = await Promise.all([Engine.start('view', surface.assets, () => !gone && failed('the engine stopped')), contentOf(surface)])
      if (gone) return engine.stop()
      parts.current = { engine, bytes }
      setStep('reading')
      await open()
    }
    begin().catch(failed)
    return () => void (gone = true)
  }, [surface, open, failed])
  return { opened, step, reason, open: (password: string) => void open(password).catch(failed) }
}
