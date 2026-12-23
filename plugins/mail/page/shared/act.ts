import { useCall, useEffect, useRef, useState, useT, useVisit, type Json } from '@a-cloud/ui'

type Method = Parameters<ReturnType<typeof useVisit>>[0]
export type Undo = { words: string; run: () => Promise<void>; seconds: number }

export type Teller = {
  message: string
  busy: boolean
  undo: Undo | null
  say: (message: string) => void
  offer: (undo: Undo | null) => void
  ask: <T extends Json>(method: Method, path: string, data?: object, options?: { files?: string[] }) => Promise<T | null>
  reload: (path: string) => Promise<void>
  run: (method: Method, path: string, data: object, then: string, done?: string) => Promise<boolean>
}

export function useTeller(): Teller {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const [message, say] = useState('')
  const [undo, setUndo] = useState<Undo | null>(null)
  const [busy, setBusy] = useState(0)
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined)
  useEffect(() => () => clearTimeout(timer.current), [])

  const offer: Teller['offer'] = (next) => {
    clearTimeout(timer.current)
    setUndo(next)
    if (next) timer.current = setTimeout(() => setUndo(null), next.seconds * 1000)
  }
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
  return { message, busy: busy > 0, undo, say, offer, ask, reload, run }
}
