import type { Answer, Link, TalkData } from '../talk/link.ts'
import { changeOf, wordsOf } from './content.ts'
import type { SealedDesk } from './desk.ts'
import type { Hall } from './state.ts'
import type { Gate } from './gate.ts'
import { codeOf, keep, type SurfaceStore } from './shelf.ts'

export type Draft = { text: string; goesUntil: number }
export const FIRST_MS = 60_000
type Input = { text?: string; quote?: string | null; key?: string; event?: string; to?: unknown }

const WORDS = /^\/c\/([^/]+)\/(say|draft|edit|spread|poll|save|remind|pin|forward|filed)(\/|$)/
const OPEN = new Set(['/reminders'])

export const draftAt = (room: string): string => `drafts/${room}`

const answered = (ok: boolean, reason: string, event: string | null = null): Answer => ({ ok, value: { event, go: null, note: null }, reason })

export const reasonOf = (error: unknown, t: (key: string) => string): string => {
  const key = `sealed.why.${codeOf(error)}`
  const told = t(key)
  return told === key ? t('sealed.why.library') : told
}

export const refusedBy = (gate: Gate, room: string): string => (gate.verdict(room) === 'closed' ? 'sealed.betrayed.title' : 'sealed.unsure.there')

const roomsIn = (to: unknown): string[] => (typeof to === 'string' ? [to] : Array.isArray(to) ? to.filter((one) => typeof one === 'string') : [])

export function guardedCall(call: Link['call'], gate: Gate, t: Link['t']): Link['call'] {
  return async (path, input: Input, files) => {
    const [, here] = WORDS.exec(path) ?? []
    if (here === undefined) return call(path, input, files)
    for (const room of [here, ...roomsIn(input.to)]) if (!(await gate.lets(room))) return answered(false, t(refusedBy(gate, room)))
    return call(path, input, files)
  }
}

type Around = { call: Link['call']; desk: SealedDesk | null; store: SurfaceStore; data: TalkData; hall: Hall | null; t: Link['t'] }

export function sealedCall({ call, desk, store, data, hall, t }: Around): Link['call'] {
  const at = `/c/${data.room}/`
  const sends = async (does: string, { text = '', quote = null, key = '', event = '' }: Input, files: string[]): Promise<Answer> => {
    if (desk === null || hall === null) return answered(false, t('sealed.why.library'))
    if (does === 'draft') {
      await keep(store, draftAt(data.room), text === '' ? null : { text, goesUntil: 0 })
      return answered(true, '')
    }
    if (text.startsWith('/')) return answered(false, t('sealed.noCommand'))
    let said = ''
    for (const [at, id] of files.entries()) said = await desk.givesFile(hall, id, text === '' && at === files.length - 1 ? key : `${key}-${at}`)
    if (text !== '' || files.length === 0) said = await desk.says(hall, does === 'edit' ? changeOf(text, event) : wordsOf(text, quote), key)
    if (does === 'say') await keep(store, draftAt(data.room), null)
    return answered(true, '', said)
  }
  return async (path, input, files = []) => {
    if (OPEN.has(path)) return answered(false, t('sealed.noCommand'))
    if (!path.startsWith(at) || !WORDS.test(path)) return call(path, input, files)
    const does = path.slice(at.length)
    if ((files.length > 0 && does !== 'say') || !['say', 'draft', 'edit'].includes(does)) return answered(false, t('sealed.notHere'))
    return sends(does, input, files).catch((error: unknown) => answered(false, reasonOf(error, t)))
  }
}
