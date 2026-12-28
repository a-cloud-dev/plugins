import { useCall, useState, type Json, type VisitOptions } from '@a-cloud/ui'
import { useWrite, type Visit } from './visits.ts'

type Method = Parameters<Visit>[0]

export type Act = {
  run: (method: Method, path: string, data?: object, done?: string, options?: VisitOptions) => Promise<boolean>
  message: string
  busy: boolean
  say: (message: string) => void
  offer: (message: string, back: () => Promise<boolean>) => void
  undo: (() => void) | null
}

export function useAct(): Act {
  const visit = useWrite()
  const [{ message, back }, setSaid] = useState<{ message: string; back: (() => Promise<boolean>) | null }>({ message: '', back: null })
  const say = (text: string) => setSaid({ message: text, back: null })
  const offer: Act['offer'] = (text, take) => setSaid({ message: text, back: take })
  const [busy, setBusy] = useState(false)
  const run: Act['run'] = async (method, path, data, done = '', options) => {
    setBusy(true)
    say('')
    const errors = await visit(method, path, data, options)
    setBusy(false)
    const [failure] = Object.values(errors)
    say(failure ?? done)
    return failure === undefined
  }
  return { run, message, busy, say, offer, undo: back === null ? null : () => void back() }
}

export function useAsk(): { ask: <T extends Json>(path: string, otherwise: T) => Promise<T>; failed: boolean } {
  const call = useCall()
  const [failed, setFailed] = useState(false)
  const ask = async <T extends Json>(path: string, otherwise: T) => {
    const { data } = await call('get', path)
    setFailed(data === undefined)
    return data === undefined ? otherwise : (data as T)
  }
  return { ask, failed }
}
