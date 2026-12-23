import { useCall, useRef, useState, useT, useVisit, type Json, type VisitOptions } from '@a-cloud/ui'

type Method = Parameters<ReturnType<typeof useVisit>>[0]

export type Act = {
  run: (method: Method, path: string, data?: object, done?: string, options?: VisitOptions) => Promise<boolean>
  quiet: (method: Method, path: string, data: object) => Promise<boolean>
  tell: <T extends Json>(path: string, data: object, words: (value: T) => string) => Promise<boolean>
  ask: <T extends Json>(path: string, otherwise: T) => Promise<T>
  go: (path: string, data: object) => Promise<void>
  place: { current: string }
  message: string
  busy: boolean
  say: (message: string) => void
}

const REASONS: Record<string, string> = { 'failed 0': 'failed.offline', 'failed 403': 'failed.right', 'failed 404': 'failed.gone' }

export function reasonOf(t: (key: string) => string, errors: Record<string, string>): string | undefined {
  const [failure] = Object.entries(errors)
  if (failure === undefined) return undefined
  const [name, text] = failure
  const isCode = name === 'call' && (text === 'invalid' || text.startsWith('failed '))
  return isCode ? t(REASONS[text] ?? 'failed') : text
}

export function useAct(): Act {
  const t = useT()
  const visit = useVisit()
  const call = useCall()
  const [message, say] = useState('')
  const [busy, setBusy] = useState(false)
  const place = useRef('/')
  const run: Act['run'] = async (method, path, data, done = '', options) => {
    setBusy(true)
    say('')
    const { errors } = await call(method, path, data)
    const failure = reasonOf(t, errors)
    if (failure === undefined) await visit('get', place.current, undefined, options)
    setBusy(false)
    say(failure ?? done)
    return failure === undefined
  }
  const quiet: Act['quiet'] = async (method, path, data) => {
    setBusy(true)
    say('')
    const { errors } = await call(method, path, data)
    setBusy(false)
    const failure = reasonOf(t, errors)
    if (failure !== undefined) say(failure)
    return failure === undefined
  }
  const tell: Act['tell'] = async (path, data, words) => {
    setBusy(true)
    say('')
    const answer = await call('post', path, data)
    setBusy(false)
    if (answer.data === undefined) {
      say(reasonOf(t, answer.errors) ?? t('failed'))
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
  const go: Act['go'] = async (path, data) => {
    setBusy(true)
    say('')
    const errors = await visit('post', path, data)
    setBusy(false)
    say(Object.values(errors)[0] ?? '')
  }
  return { run, go, place, quiet, tell, ask, message, busy, say }
}
