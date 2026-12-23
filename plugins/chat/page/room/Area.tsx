import { Surface, useState, useSurface, useT, useVisit, type Json } from '@a-cloud/ui'
import type { TalkData } from '../../surface/talk/link.ts'
import type { MessageView, PostPath, Talk } from '../generated.ts'
import type { Act, Outcome } from '../shared/act.ts'
import { isChannel, pathOf, titleOf } from '../shared/rooms.ts'
import { statusText } from '../shared/status.ts'
import type { Wished } from './Wishes.tsx'

const MOST_PAGES = 5
const MOST_LETTERS = 180_000

export function fitted(messages: MessageView[], older: string | null, room = MOST_LETTERS): { messages: MessageView[]; older: string | null } {
  let left = room
  let from = messages.length
  while (from > 0) {
    left -= JSON.stringify(messages[from - 1]).length
    if (left < 0) break
    from -= 1
  }
  const kept = messages.slice(from)
  return { messages: kept, older: from === 0 ? older : String(kept[0]?.cursor ?? older) }
}

type Called = { id: number; path: string; input: Record<string, Json>; files: string[] }
type Props = { data: Talk; act: Act; onWish: (wished: Wished) => void; onLink: (address: string) => void; onKey: (does: string) => void }

function dataOf({ frame, room, head, messages, older, newer, at, thread, seen, typing }: Talk, title: string): TalkData {
  const threaded = thread && { ...thread, ...fitted(thread.messages, thread.older, 60_000) }
  const other = room.kind === 'direct' ? head.members.find((member) => member.person !== frame.me) : undefined
  return {
    ...fitted(messages, older),
    newer,
    at,
    thread: threaded,
    seen,
    typing: typing.slice(0, 5),
    room: room.id,
    title,
    direct: !isChannel(room),
    topic: isChannel(room) || !other ? head.topic : statusText(other.status),
    me: frame.me,
    name: frame.name,
    people: head.members.filter((member) => member.membership === 'join').map((member) => member.name).slice(0, 500),
    channels: frame.rooms.filter(isChannel).map((one) => one.name),
    canSend: head.can_send,
    canManage: head.can_manage,
    encrypted: room.encrypted,
    draft: head.draft,
    readUpTo: head.read_up_to,
    flagged: head.flagged,
    latest: head.latest,
    unread: room.unread,
  }
}

function filesOf(messages: MessageView[]): Record<string, string> {
  const addresses = messages.flatMap(({ kind, file }) => (file && (kind === 'image' || file.media_type.startsWith('image/')) ? [`i:${file.address}`] : []))
  return Object.fromEntries(addresses.map((address) => [address, address]))
}

export function Area({ data, act, onWish, onLink, onKey }: Props) {
  const t = useT()
  const visit = useVisit()
  const canvas = useSurface()
  const { room, messages, thread, older, newer, panel } = data
  const [shown, show] = useState({ room: room.id, pages: 1 })
  const pages = shown.room === room.id ? shown.pages : 1
  const all = [...messages, ...(thread?.messages ?? [])]
  const open = (more: Record<string, string | number | null | undefined>) => void visit('get', pathOf(room.id, { at: data.at, pages: pages > 1 ? pages : undefined, ...more }), undefined, { background: true })
  const earlier = () => {
    if (older === null) return
    if (data.at !== null || newer !== null || pages >= MOST_PAGES) return void visit('get', pathOf(room.id, { before: older }))
    show({ room: room.id, pages: pages + 1 })
    open({ thread: thread?.root, panel, pages: pages + 1 })
  }
  const answer = async ({ id, path, input, files }: Called) => {
    const { ok, value, reason } = await act.ask<Outcome>(path as PostPath, input, files)
    canvas.send('answer', { id, ok, value: value ?? null, reason })
  }
  const heard: Record<string, (said: Json) => void> = {
    call: (said) => void answer(said as unknown as Called),
    say: (said) => act.say(String(said)),
    go: (said) => act.go(String(said)),
    link: (said) => onLink(String(said)),
    key: (said) => (said === 'details' ? open({ panel: panel ? null : 'about' }) : said === 'searchHere' ? act.go(`/search?query=${encodeURIComponent(`in:"${room.name}" `)}`) : onKey(String(said))),
    thread: (said) => open({ thread: said === null ? null : String(said) }),
    older: earlier,
    newer: () => void visit('get', pathOf(room.id, { after: newer })),
    newest: () => void visit('get', pathOf(room.id)),
    file: (said) => wish('file', String(said)),
    wish: (said) => {
      const { wish: what, message } = said as { wish: 'remind' | 'forward' | 'delete'; message: string }
      wish(what, message)
    },
  }
  const wish = (what: NonNullable<Wished>['wish'], id: string) => {
    const message = all.find((one) => one.id === id)
    if (message) onWish({ wish: what, message })
  }
  return <Surface name="talk" label={titleOf(room, t('room.nameless'))} surface={canvas} data={dataOf(data, titleOf(room, t('room.nameless')))} files={filesOf(all)} onMessage={({ type, data: said }) => heard[type]?.(said)} />
}
