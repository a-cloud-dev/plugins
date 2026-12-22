import { useCall, useState, useVisit, type Json, type VisitOptions } from '@a-cloud/ui'

type Method = Parameters<ReturnType<typeof useVisit>>[0]

export type Act = {
  run: (method: Method, path: string, data?: object, done?: string, options?: VisitOptions) => Promise<boolean>
  message: string
  busy: boolean
  say: (message: string) => void
}

export function useAct(): Act {
  const visit = useVisit()
  const [message, say] = useState('')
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
  return { run, message, busy, say }
}

export function useAsk(): <T extends Json>(path: string, otherwise: T) => Promise<T> {
  const call = useCall()
  return async <T extends Json>(path: string, otherwise: T) => {
    const { data } = await call('get', path)
    return data === undefined ? otherwise : (data as T)
  }
}
