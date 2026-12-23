import { useCall, useState, useT, useVisit, type Json, type VisitOptions } from '@a-cloud/ui'

type Method = Parameters<ReturnType<typeof useVisit>>[0]

export type Act = {
  run: (method: Method, path: string, data?: object, done?: string, options?: VisitOptions) => Promise<boolean>
  quiet: (method: Method, path: string, data: object) => Promise<boolean>
  tell: <T extends Json>(path: string, data: object, words: (value: T) => string) => Promise<boolean>
  ask: <T extends Json>(path: string, otherwise: T) => Promise<T>
  message: string
  busy: boolean
  say: (message: string) => void
}

export function useAct(): Act {
  const t = useT()
  const visit = useVisit()
  const call = useCall()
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
  const quiet: Act['quiet'] = async (method, path, data) => {
    setBusy(true)
    say('')
    const { errors } = await call(method, path, data)
    setBusy(false)
    const [failure] = Object.entries(errors)
    if (failure) say(failure[0] === 'call' ? t('failed') : failure[1])
    return failure === undefined
  }
  const tell: Act['tell'] = async (path, data, words) => {
    setBusy(true)
    say('')
    const answer = await call('post', path, data)
    setBusy(false)
    if (answer.data === undefined) {
      say(t('failed'))
      return false
    }
    say(words(answer.data as Parameters<typeof words>[0]))
    return true
  }
  const ask: Act['ask'] = async (path, otherwise) => {
    const { data } = await call('get', path)
    if (data === undefined) say(t('failed'))
    return data === undefined ? otherwise : (data as typeof otherwise)
  }
  return { run, quiet, tell, ask, message, busy, say }
}
