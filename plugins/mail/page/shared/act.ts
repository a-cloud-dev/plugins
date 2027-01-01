import { useCall, useEffect, useRef, useShared, useState, useT, type Json } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { addressTitle, fill } from './format.ts'
import { boxed, inBoxOf, shownBox } from './paths.ts'
import { isLost, useGoing } from './visit.ts'

type Method = Parameters<ReturnType<typeof useGoing>>[0]
export type Undo = { words: string; note?: string; run: () => Promise<boolean | string>; seconds: number; quiet?: boolean; until?: number; also?: { words: string; run: () => Promise<boolean> } }
type Offered = Undo & { at: number; since: number }

export type Teller = {
  message: string
  busy: boolean
  undo: Offered | null
  say: (message: string) => void
  add: (message: string) => void
  offer: (undo: Undo) => void
  takeBack: (undo?: Offered) => Promise<void>
  ask: <T extends Json>(method: Method, path: string, data?: object, options?: { files?: string[] }) => Promise<T | null>
  reload: (path: string) => Promise<void>
  run: (method: Method, path: string, data: object, then: string, done?: string) => Promise<boolean>
  block: (address: string, on: boolean) => Promise<boolean>
}

export const saidOf = ({ words, note = '' }: Pick<Undo, 'words' | 'note'>): string => (note === '' ? words : `${words}. ${note}`)

export const within = (frame: { person: string }, teller: Teller): Teller => ({ ...teller, ask: (method, path, data, options) => teller.ask(method, inBoxOf(frame, path), data, options) })

const KEPT = 20
export const TOAST_SECONDS = 8

function useUndo(say: (message: string) => void) {
  const t = useT()
  const [undo, setUndo] = useShared<Offered | null>('undo.shown', null)
  const [, setOffered] = useShared('undo.last', 0)
  const [, setKept] = useShared<Offered[]>('undo.kept', [])
  const [, setRunning] = useShared<{ last: Promise<void> }>('undo.running', { last: Promise.resolve() })
  const own = useRef<number[]>([])
  useEffect(
    () => () => {
      const isOwn = (one: Offered) => own.current.includes(one.at)
      setKept((held) => held.filter((one) => !isOwn(one)))
      setUndo((shown) => (shown && isOwn(shown) ? null : shown))
    },
    [],
  )

  const offer: Teller['offer'] = (given) => {
    let at = 0
    setOffered((last) => (at = last + 1))
    const next = { ...given, at, since: Date.now() }
    own.current = [...own.current, at].slice(-KEPT)
    setKept((held) => [...held, next].slice(-KEPT))
    if (next.quiet) return
    say('')
    setUndo(next)
    setTimeout(() => setUndo((shown) => (shown?.at === at ? null : shown)), (Math.max(next.seconds, TOAST_SECONDS) + 1) * 1000)
  }
  const takeBack: Teller['takeBack'] = (chosen) => {
    let one = chosen
    setKept((held) => {
      const young = held.filter((other) => other.until === undefined || other.until > Date.now())
      one ??= young.at(-1)
      return young.filter((other) => other !== one)
    })
    const taken = one
    if (!taken) {
      say(t('undo.none'))
      return Promise.resolve()
    }
    setUndo((shown) => (shown === taken ? null : shown))
    let done = Promise.resolve()
    setRunning(({ last }) => {
      done = last.then(async () => {
        const done = await taken.run()
        if (done !== false) return say(done === true ? fill(t('undone'), { what: taken.words }) : done)
        setKept((held) => [...held, taken].slice(-KEPT))
      })
      return { last: done }
    })
    return done
  }
  return { undo, offer, takeBack }
}

export function useTeller(): Teller {
  const t = useT()
  const call = useCall()
  const visit = useGoing()
  const [message, say] = useState('')
  const add = (more: string) => say((told) => (told === '' ? more : `${told.replace(/\.$/, '')}. ${more}`))
  const { undo, offer, takeBack } = useUndo(say)
  const [busy, setBusy] = useState(0)
  const box = shownBox()

  const refused = (errors: Record<string, string>): boolean => {
    const [failure] = Object.entries(errors)
    if (!failure) return false
    const [name, reason] = failure
    if (name === 'visit' && !isLost(reason)) return true
    say(isLost(reason) && (name === 'call' || name === 'visit') ? t('failed') : reason)
    return true
  }
  const ask: Teller['ask'] = async (method, path, data, options) => {
    setBusy((held) => held + 1)
    say('')
    const answer = await call(method, boxed(path, box), data, options)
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
  const block: Teller['block'] = async (address, on) => {
    if ((await ask('post', post('/block'), { address, on })) === null) return false
    say(fill(t(on ? 'sender.blocked' : 'sender.unblocked'), { address: addressTitle(address) }))
    return true
  }
  return { message, busy: busy > 0, undo, say, add, offer, takeBack, ask, reload, run, block }
}
