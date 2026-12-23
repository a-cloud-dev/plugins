import type { SurfaceArea } from '@a-cloud/ui/surface'
import type { MessageView, Quote, Talk } from '../../page/generated.ts'

export type SharedWish = 'remind' | 'forward' | 'delete'
export type TalkData = Pick<Talk, 'messages' | 'older' | 'newer' | 'at' | 'thread' | 'seen' | 'typing'> & {
  room: string
  title: string
  direct: boolean
  topic: string
  me: string
  name: string
  people: string[]
  channels: string[]
  canSend: boolean
  canManage: boolean
  encrypted: boolean
  draft: string
  readUpTo: string | null
  flagged: string | null
  latest: string | null
  unread: number
}

export type Answer = { ok: boolean; value: { event: string | null; go: string | null; note: string | null } | null; reason: string }
export type Pending = { key: string; text: string; files: number; failed: string; thread: string | null; quote: string | null; again: () => void }

export type Link = {
  data: TalkData
  t: (key: string) => string
  locale: string
  call: (path: string, input: object, files?: string[]) => Promise<Answer>
  tell: (type: string, data?: string | null) => void
  wish: (wish: SharedWish, message: MessageView) => void
  upload: (name: string, blob: Blob) => Promise<string>
  read: (name: string) => Promise<ArrayBuffer>
  addressOf: (message: MessageView) => string
  files: readonly string[]
}

export type { MessageView, Quote }

let count = 0

export function callsOf(surface: SurfaceArea<TalkData>): Link['call'] {
  const waiting = new Map<number, (answer: Answer) => void>()
  surface.onMessage(({ type, data }) => {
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

export const newKey = (): string => `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 12)}`
