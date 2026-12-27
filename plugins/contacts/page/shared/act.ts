import { useCall, useRef, useState, useT, useVisit, type Json, type VisitOptions } from '@a-cloud/ui'
import { acted } from './undo.ts'

type Rest = { rest?: object } | null | undefined

type Method = Parameters<ReturnType<typeof useVisit>>[0]

export type Act = {
  run: (method: Method, path: string, data?: object, done?: string, options?: VisitOptions) => Promise<boolean>
  set: (path: string, data: object, done?: string) => Promise<boolean>
  quiet: (method: Method, path: string, data: object) => Promise<boolean>
  tell: <T extends Json>(path: string, data: object, words: (value: T) => string) => Promise<boolean>
  ask: <T extends Json>(path: string, otherwise: T, silent?: boolean) => Promise<T>
  go: (path: string, data: object) => Promise<void>
  place: { current: string }
  message: string
  again: (() => void) | undefined
  busy: boolean
  say: (message: string) => void
}

const REASONS: Record<string, string> = { 'failed 0': 'failed.offline', 'failed 403': 'failed.right', 'failed 404': 'failed.gone' }

export function reasonOf(t: (key: string) => string, errors: Record<string, string>): string | undefined {
  const [failure] = Object.entries(errors)
  if (failure === undefined) return undefined
  const [name, text] = failure
  if (name === 'conflict') return t('clash')
  const isCode = name === 'visit' || (name === 'call' && (text === 'invalid' || text.startsWith('failed ')))
  return isCode ? t(REASONS[text] ?? 'failed') : text
}

const LOST: Record<string, string> = { 'failed 0': 'lost.offline', 'failed 500': 'lost', 'failed 502': 'lost', 'failed 503': 'lost', 'failed 504': 'lost' }

export const formError = (t: (key: string) => string, { '': own, visit }: Record<string, string>): string | undefined => (visit === undefined ? own : reasonOf(t, { visit }))

export function useAct(): Act {
  const t = useT()
  const visit = useVisit()
  const once = useCall()
  const [{ message, again }, tellOf] = useState<Pick<Act, 'message' | 'again'>>({ message: '', again: undefined })
  const say = (words: string) => tellOf({ message: words, again: undefined })
  const [busy, setBusy] = useState(false)
  const place = useRef('/')
  const isBegun = useRef(false)
  const call: typeof once = async (method, path, data) => {
    if (method !== 'get') acted()
    isBegun.current = false
    let answer = await once(method, path, data)
    const sums: Record<string, number> = {}
    for (;;) {
      const found = answer.data as Rest
      const isTold = found !== null && typeof found === 'object' && !Array.isArray(found)
      if (!isTold) return answer
      for (const [name, value] of Object.entries(found as object)) if (typeof value === 'number') sums[name] = (sums[name] ?? 0) + value
      if (!found.rest) return { ...answer, data: { ...found, ...sums } as Json }
      isBegun.current = true
      say(t('going.on'))
      answer = await once(method, path, found.rest)
    }
  }
  const send = async (method: Method, path: string, data?: object, done = '', options?: VisitOptions) => {
    setBusy(true)
    say('')
    const { errors } = await call(method, path, data)
    const failure = reasonOf(t, errors)
    if (failure === undefined || isBegun.current) await visit('get', place.current, undefined, options)
    setBusy(false)
    say(failure ?? done)
    return { isDone: failure === undefined, lost: LOST[errors.visit ?? errors.call ?? ''] }
  }
  const run: Act['run'] = async (method, path, data, done = '', options) => (await send(method, path, data, done, options)).isDone
  const set: Act['set'] = async (path, data, done) => {
    const { isDone, lost } = await send('put', path, data, done)
    if (lost !== undefined) tellOf({ message: t(lost), again: () => void set(path, data, done) })
    return isDone
  }
  const quiet: Act['quiet'] = async (method, path, data) => {
    setBusy(true)
    say('')
    const { errors } = await call(method, path, data)
    setBusy(false)
    const failure = reasonOf(t, errors)
    say(failure ?? '')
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
  const ask: Act['ask'] = async (path, otherwise, silent = false) => {
    const { data } = await call('get', path)
    if (data === undefined && !silent) say(t('failed'))
    return data === undefined ? otherwise : (data as typeof otherwise)
  }
  const go: Act['go'] = async (path, data) => {
    acted()
    setBusy(true)
    say('')
    const errors = await visit('post', path, data)
    setBusy(false)
    say(reasonOf(t, errors) ?? '')
  }
  return { run, set, go, place, quiet, tell, ask, message, again, busy, say }
}
