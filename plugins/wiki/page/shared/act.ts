import { useCall, useState, useT, type Json, type VisitOptions } from '@a-cloud/ui'
import { useWrite, type Visit } from './visits.ts'

type Method = Parameters<Visit>[0]

export type Act = {
  run: (method: Method, path: string, data?: object, done?: string, options?: VisitOptions) => Promise<boolean>
  message: string
  busy: boolean
  say: (message: string) => void
}

export function useAct(): Act {
  const t = useT()
  const visit = useWrite()
  const [message, say] = useState('')
  const [busy, setBusy] = useState(false)
  const run: Act['run'] = async (method, path, data, done = '', options) => {
    setBusy(true)
    say('')
    const errors = await visit(method, path, data, options)
    setBusy(false)
    const [failure] = Object.values(errors)
    say(errors.visit === 'busy' ? t('act.busy') : (failure ?? done))
    return failure === undefined
  }
  return { run, message, busy, say }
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
