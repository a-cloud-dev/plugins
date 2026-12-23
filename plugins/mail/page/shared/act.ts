import { useCall, useEffect, useRef, useState, useT, useVisit, type Json } from '@a-cloud/ui'
import { fill } from './format.ts'

type Method = Parameters<ReturnType<typeof useVisit>>[0]
export type Undo = { words: string; run: () => Promise<boolean>; seconds: number; quiet?: boolean; until?: number }

export type Teller = {
  message: string
  busy: boolean
  undo: (Undo & { at: number }) | null
  say: (message: string) => void
  offer: (undo: Undo) => void
  takeBack: (undo?: Undo) => Promise<void>
  ask: <T extends Json>(method: Method, path: string, data?: object, options?: { files?: string[] }) => Promise<T | null>
  reload: (path: string) => Promise<void>
  run: (method: Method, path: string, data: object, then: string, done?: string) => Promise<boolean>
}

const KEPT = 20
export const TOAST_SECONDS = 8

function useUndo(say: (message: string) => void) {
  const t = useT()
  const [undo, setUndo] = useState<(Undo & { at: number }) | null>(null)
  const offered = useRef(0)
  const kept = useRef<Undo[]>([])
  const running = useRef<Promise<void>>(Promise.resolve())
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined)
  useEffect(() => () => clearTimeout(timer.current), [])

  const offer: Teller['offer'] = (given) => {
    offered.current += 1
    const next = { ...given, at: offered.current }
    kept.current = [...kept.current, next].slice(-KEPT)
    if (next.quiet) return
    clearTimeout(timer.current)
    setUndo(next)
    timer.current = setTimeout(() => setUndo(null), (Math.max(next.seconds, TOAST_SECONDS) + 1) * 1000)
  }
  const takeBack: Teller['takeBack'] = (chosen) => {
    kept.current = kept.current.filter((one) => one.until === undefined || one.until > Date.now())
    const one = chosen ?? kept.current.at(-1)
    if (!one) {
      say(t('undo.none'))
      return Promise.resolve()
    }
    kept.current = kept.current.filter((other) => other !== one)
    setUndo((shown) => (shown === one ? null : shown))
    running.current = running.current.then(async () => {
      if (await one.run()) return say(fill(t('undone'), { what: one.words }))
      kept.current = [...kept.current, one].slice(-KEPT)
    })
    return running.current
  }
  return { undo, offer, takeBack }
}

export function useTeller(): Teller {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const [message, say] = useState('')
  const { undo, offer, takeBack } = useUndo(say)
  const [busy, setBusy] = useState(0)

  const refused = (errors: Record<string, string>): boolean => {
    const [failure] = Object.entries(errors)
    if (!failure) return false
    const [name, reason] = failure
    if (name === 'visit') return true
    say(name === 'call' && reason.startsWith('failed') ? t('failed') : reason)
    return true
  }
  const ask: Teller['ask'] = async (method, path, data, options) => {
    setBusy((held) => held + 1)
    say('')
    const answer = await call(method, path, data, options)
    setBusy((held) => held - 1)
    return refused(answer.errors) ? null : ((answer.data ?? true) as never)
  }
  const reload: Teller['reload'] = async (path) => void (await visit('get', path, undefined, { background: true }))
  const run: Teller['run'] = async (method, path, data, then, done = '') => {
    if ((await ask(method, path, data)) === null) return false
    await reload(then)
    say(done)
    return true
  }
  return { message, busy: busy > 0, undo, say, offer, takeBack, ask, reload, run }
}
