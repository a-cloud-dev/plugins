import type { SurfaceArea } from '@a-cloud/ui/surface'
import type { AnswersView, BookmarkView, CallLine, MessageView, NoticeLine, Quote, Ringing, SealedRoom, Talk } from '../../page/generated.ts'
import type { Begins } from '../../page/shared/beginning.ts'
import { RELAYED } from './keys.ts'
import type { Chosen } from '../../page/room/Choosing.tsx'
import type { Current, Part } from '../../page/room/Area.tsx'
import type { Sealed } from '../sealed/useSealed.ts'
import type { Rail } from '../../page/shared/rail.ts'

type SharedWish = 'remind' | 'forward' | 'keep'
export type TalkData = Pick<Talk, 'messages' | 'older' | 'newer' | 'at' | 'thread' | 'seen' | 'typing' | 'panel' | 'meeting' | 'list'> & {
  room: string
  title: string
  kind: string
  posts: boolean
  about: string
  team: string
  me: string
  name: string
  people: string[]
  others: { id: string; name: string; team: string }[]
  tags: { name: string; mine: boolean }[]
  joined: number
  alone: boolean
  channels: string[]
  shut: boolean
  canSend: boolean
  canBegin: boolean
  canManage: boolean
  encrypted: boolean
  sealed: SealedRoom | null
  starred: boolean
  shelf: number | null
  notify: string
  links: BookmarkView[]
  pins: number
  pin: { id: string; thread: string | null; name: string; words: string } | null
  draft: string
  readUpTo: string | null
  flagged: string | null
  latest: string | null
  unread: number
  answers: AnswersView[]
  inCall: number | null
}
export type DeskData = { rail: Rail; open: TalkData | null; resting: boolean; notices: NoticeLine[] | null; calls: CallLine[] | null; ringing: Ringing | null; leaving: string[]; barred: boolean; signs: string[]; part: Part; current: Current; begins: Begins | null; sealing: string | null; asks: boolean; away: boolean }

export const MOST_ALSO = 10

export const NOTHING: TalkData = {
  messages: [], older: null, newer: null, at: null, thread: null, seen: [], typing: [], panel: null, meeting: null, list: null, room: '', title: '', kind: '', posts: false, about: '', team: '', me: '', name: '', people: [], joined: 0, alone: false, channels: [], tags: [], others: [],
  shut: false, canSend: false, canBegin: false, canManage: false, encrypted: false, sealed: null, starred: false, shelf: null, notify: '', links: [], pins: 0, pin: null, draft: '', readUpTo: null, flagged: null, latest: null, unread: 0, answers: [], inCall: null,
}

export type Answer = { ok: boolean; value: { event: string | null; go: string | null; note: string | null; events?: string[] } | null; reason: string }
export type Pending = { key: string; text: string; files: number; failed: string; thread: string | null; quote: string | null; level: string; event: string; again: () => void }

type Told = string | null | Record<string, string | number | null> | Record<string, string | number>[]

export type Link = {
  data: TalkData
  rail: Rail
  ringing: Ringing | null
  leaving: string[]
  barred: boolean
  signs: string[]
  part: Part
  current: Current
  begins: Begins | null
  sealed: Sealed
  t: (key: string) => string
  locale: string
  call: (path: string, input: object, files?: string[]) => Promise<Answer>
  tell: (type: string, data?: Told) => void
  wish: (wish: SharedWish, messages: MessageView[]) => void
  open: (address: string) => Promise<void>
  download: (name: string) => Promise<void>
  upload: (name: string, blob: Blob) => Promise<string>
  read: (name: string) => Promise<ArrayBuffer>
  addressOf: (path: string) => string
  files: readonly string[]
  around: Pick<SurfaceArea, 'menu' | 'theme' | 'onTheme' | 'dialog' | 'download'>
} & Pick<SurfaceArea, 'menu' | 'emoji' | 'onHold'>

export type { MessageView, Quote }

let count = 0

export function callsOf(surface: SurfaceArea<DeskData>): Link['call'] {
  const waiting = new Map<number, (answer: Answer) => void>()
  surface.onMessage(({ type, data }) => {
    if (type === 'do') dispatchEvent(new CustomEvent(RELAYED, { detail: data }))
    if (type === 'chosen') dispatchEvent(new CustomEvent(PICKED, { detail: data }))
    if (type !== 'answer') return
    const { id, ...answer } = data as unknown as Answer & { id: number }
    waiting.get(id)?.(answer)
    waiting.delete(id)
  })
  return (path, input, files = []) =>
    new Promise((resolve) => {
      count += 1
      waiting.set(count, resolve)
      surface.send('call', { id: count, path, input: input as Record<string, string>, files })
    })
}

export const PICKED = 'picked'
export type PickedFile = Chosen

export const newKey = (): string => `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 12)}`

export const isChannelRoom = (data: Pick<TalkData, 'kind'>): boolean => data.kind === 'channel'

export function onlyOnce<Value>(work: () => Promise<Value>): () => Promise<Value> {
  let doing: Promise<Value> | null = null
  return () => {
    doing ??= work().catch((error: unknown) => {
      doing = null
      throw error
    })
    return doing
  }
}
