import { get, type GetPath } from '../generated.ts'

export type Where = { place: string; query: string; unread: boolean }

const MARK = 'mailbox:'
const OWN = /^\/(absence|cancel|drafts|forwards|imports|mailboxes|send|signatures|suggest|templates|troubles)\b/

let box = ''

export const boxOf = (person: string): string => (person.startsWith(MARK) ? person.slice(MARK.length) : '')

export const stayIn = (person: string): string => (box = boxOf(person))

export const shownBox = (): string => box

export function boxed(path: string, id = box): string {
  if (id === '' || OWN.test(path) || /[?&]box=/.test(path)) return path
  return `${path}${path.includes('?') ? '&' : '?'}box=${id}`
}

export const boxPath = (id: number | null): GetPath => (id === null ? get('/') : (`/?box=${id}` as GetPath))

export function mailPath({ place, query, unread }: Where, extra: Record<string, string> = {}): GetPath {
  const all: Record<string, string> = { box, in: place === 'inbox' ? '' : place, q: query, unread: unread ? '1' : '', ...extra }
  const parts = Object.entries(all).filter(([, value]) => value !== '')
  const search = parts.map(([name, value]) => `${name}=${encodeURIComponent(value)}`).join('&')
  return search === '' ? get('/') : (`/?${search}` as GetPath)
}

export const placePath = (place: string): GetPath => mailPath({ place, query: '', unread: false })

export function morePath(where: Where, after: string): GetPath {
  const search = mailPath(where, { after }).slice(2)
  return `/more?${search}` as GetPath
}

export const setupPath = (tab: string): GetPath => `/settings?${box === '' ? '' : `box=${box}&`}tab=${tab}` as GetPath
