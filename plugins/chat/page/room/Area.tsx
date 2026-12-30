import { Surface, useEffect, useRef, useRemember, useState, useSurface, useT, useVisit, type Json } from '@a-cloud/ui'
import type { DeskData, TalkData } from '../../surface/talk/link.ts'
import type { CallLine, Frame, MessageView, NoticeLine, PostPath, Talk } from '../generated.ts'
import type { Act, Outcome } from '../shared/act.ts'
import type { Begins } from '../shared/beginning.ts'
import { quickOf, withSign } from '../shared/emoji.ts'
import { keep, newest, writtenIn, type Drafts } from '../shared/drafts.ts'
import { isPicture, wordsOf } from '../shared/carried.ts'
import type { Rail } from '../shared/rail.ts'
import { startCall, isListed } from '../shared/keys.ts'
import { ownOf, railOf } from '../shared/rail.ts'
import { closes } from '../shared/closed.ts'
import { calledOf, isChannel, isOwn, pathOf, titleOf } from '../shared/rooms.ts'
import { presenceText, statusText } from '../shared/status.ts'
import { useChoosing } from './Choosing.tsx'
import { useLeaving } from './leaving.ts'
import type { Wished } from './Wishes.tsx'

const MOST_PAGES = 5
const MOST_LETTERS = 236_000
const MOST_MESSAGES = 150_000
const WRITING = /^\/c\/([^/]+)\/(draft|say)$/
const drafts: Drafts = new Map()

function remember(path: string, input: Record<string, Json>, drawn: string): void {
  const [, room = '', does] = WRITING.exec(path) ?? []
  if (room !== '') keep(drafts, writtenIn(room, input.thread as string | null), does === 'draft' ? String(input.text) : '', drawn)
}

const lengthOf = (value: unknown): number => JSON.stringify(value).length

export function fitted(messages: MessageView[], older: string | null, room: number): { messages: MessageView[]; older: string | null } {
  let left = room
  let from = messages.length
  while (from > 0) {
    left -= lengthOf(messages[from - 1])
    if (left < 0) break
    from -= 1
  }
  const kept = messages.slice(from)
  return { messages: kept, older: from === 0 ? older : String(kept[0]?.cursor ?? older) }
}

function first<T>(list: T[], room: number): T[] {
  let left = room
  return list.filter((one) => (left -= lengthOf(one)) >= 0)
}

type Say = (key: string) => string

const pinOf = (pin: MessageView | undefined, t: Say): TalkData['pin'] => (pin === undefined ? null : { id: pin.id, thread: pin.thread, name: pin.name, words: wordsOf(pin, t).slice(0, 200) })

export function othersOf({ rooms, teams }: Frame, here: string): TalkData['others'] {
  return rooms.flatMap((one) => {
    const team = teams.find((known) => known.id === one.team)
    const isOpen = one.posts && one.id !== here && !one.invited && !one.encrypted && !one.entering && team?.shut !== true
    return isOpen ? [{ id: one.id, name: one.name, team: team?.name ?? '' }] : []
  }).slice(0, 300)
}

function talkOf(data: Talk, t: Say): TalkData {
  const { frame, room, head, older, newer, at, seen, typing, panel, meeting, call } = data
  const joined = head.members.filter((member) => member.membership === 'join')
  const other = room.kind === 'direct' ? head.members.find((member) => member.person !== frame.me) : undefined
  const here = call?.seats.filter((seat) => seat.here).length ?? 0
  return {
    messages: [],
    older,
    newer,
    at,
    seen,
    panel,
    meeting,
    list: data.list,
    thread: data.thread && { ...data.thread, draft: newest(drafts, writtenIn(room.id, data.thread.root), data.thread.draft, head.drawn), ...fitted(data.thread.messages, data.thread.older, 45_000) },
    typing: typing.slice(0, 5),
    room: room.id,
    title: calledOf(room, frame.name, t),
    kind: room.kind,
    posts: room.posts,
    about: other ? [presenceText(other.status, t), statusText(other.status)].filter(Boolean).join(' · ') : head.topic,
    team: frame.teams.find((team) => team.id === room.team)?.name ?? '',
    me: frame.me,
    name: frame.name,
    people: joined.map((member) => member.name).slice(0, 500),
    others: room.posts ? othersOf(frame, room.id) : [],
    tags: head.tags,
    joined: joined.length,
    alone: isOwn(room, frame.name),
    channels: frame.rooms.filter(isChannel).map((one) => one.name).slice(0, 300),
    shut: frame.teams.some((team) => team.id === room.team && team.shut),
    canSend: head.can_send,
    canBegin: head.can_begin,
    canManage: head.can_manage,
    encrypted: room.encrypted,
    sealed: head.sealed,
    starred: room.starred,
    shelf: room.shelf,
    notify: head.notify,
    links: head.bookmarks,
    pins: data.pins.length,
    pin: pinOf(data.pins[0], t),
    draft: newest(drafts, writtenIn(room.id, null), head.draft, head.drawn),
    readUpTo: head.read_up_to,
    flagged: head.flagged,
    latest: head.latest,
    unread: room.unread,
    answers: first(data.answers, 25_000),
    inCall: call && here > 0 ? here : null,
  }
}

const TAKES_FOCUS = new Set(['dial', 'focusList', 'focusWriting'])

export type Part = 'all' | 'list' | 'room'
export type Current = { room: string; at: string | null }
export type Relay = { does: string; count: number } | null
type Fixed = 'current' | 'leaving' | 'barred' | 'signs' | 'part' | 'begins'

export function deskOf(frame: Frame, area: Rail['area'], data: Talk | null, t: Say, notices: NoticeLine[] | null = null, calls: CallLine[] | null = null, current = data?.room.id, part: Part = 'all'): Omit<DeskData, Fixed> {
  const rail = notices || calls || part === 'room' ? { area, groups: [], shelves: frame.shelves, more: false, own: ownOf(frame) } : railOf(frame, area, t('you.said'), current, t('files.file'))
  const told = notices && first(notices, 60_000)
  const { ringing, sealing, sealed_away: away } = frame
  const asks = sealing !== null && frame.has_keys
  if (data === null) return { rail, open: null, resting: false, notices: told, calls: calls && first(calls, 60_000), ringing, sealing, asks, away }
  const open = talkOf(data, t)
  const left = Math.min(MOST_MESSAGES, MOST_LETTERS - lengthOf(rail) - lengthOf(told) - lengthOf(open))
  return { rail, open: { ...open, ...fitted(data.messages, data.older, left) }, resting: data.resting, notices: told, calls: null, ringing, sealing, asks, away }
}

function filesOf(messages: MessageView[]): Record<string, string> {
  const addresses = messages.flatMap((message) => {
    const { file } = message
    if (!file?.ready) return []
    return [...(file.node === null ? [`d:${file.address}`] : []), ...(file.node !== null || isPicture(message) ? [`i:${file.address}`] : [])]
  })
  return Object.fromEntries(addresses.map((address) => [address, address]))
}

type Called = { id: number; path: string; input: Record<string, Json>; files: string[] }
type Heard = Record<string, (said: Json) => void>
type Props = { frame: Frame; area: Rail['area']; data: Talk | null; notices: NoticeLine[] | null; calls: CallLine[] | null; act: Act; onWish: (wished: Wished) => void; onKey: (does: string, value?: string) => void; barred: boolean; part?: Part; current?: Current; relay?: Relay; onStation?: (device: string) => void; onRelay?: (does: string) => void; begins?: Begins; onWritten?: (words: string) => void; onLookup?: () => void }

function useTalk({ data, act, onWish, onKey, onRelay }: Props): Heard {
  const visit = useVisit()
  const [shown, show] = useState({ room: '', pages: 1 })
  if (data === null) return { key: (said) => onKey(String(said)) }
  const { room, messages, thread, older, newer, panel } = data
  const pages = shown.room === room.id ? shown.pages : 1
  const open = (more: Record<string, string | number | null | undefined>) => void visit('get', pathOf(room.id, { list: data.list, at: data.at, pages: pages > 1 ? pages : undefined, ...more }), undefined, { background: true })
  const wish = (what: NonNullable<Wished>['wish'], ids: string[]) => {
    const known = [...messages, ...(thread?.messages ?? [])]
    const wanted = ids.flatMap((id) => known.find((one) => one.id === id) ?? [])
    const [message, ...more] = wanted
    if (message) onWish({ wish: what, message, more })
    return message
  }
  return {
    key: (said) => (said === 'searchHere' && room.encrypted ? onRelay?.('seek') : said === 'searchHere' ? act.go(`/search?query=${encodeURIComponent(`in:"${room.name}" `)}`) : onKey(String(said))),
    thread: (said) => open({ thread: said === null ? null : String(said), panel }),
    panel: (said) => open({ panel: said === null ? null : String(said), thread: said === null ? thread?.root : null }),
    older: () => {
      if (older === null) return
      if (data.at !== null || newer !== null || pages >= MOST_PAGES) return void visit('get', pathOf(room.id, { before: older, list: data.list }))
      show({ room: room.id, pages: pages + 1 })
      open({ thread: thread?.root, panel, pages: pages + 1 })
    },
    newer: () => void visit('get', pathOf(room.id, { after: newer, list: data.list })),
    newest: () => void visit('get', pathOf(room.id, { list: data.list })),
    file: (said) => {
      const sealed = [...messages, ...(thread?.messages ?? [])].find((one) => one.id === said && one.sealed !== null)
      const found = sealed ?? wish('file', [String(said)])
      if (found?.file && !found.file.ready && (found.file.node === null || isPicture(found))) open({ thread: thread?.root, panel, file: found.file.address })
    },
    wish: (said) => {
      const { wish: what, messages: ids } = said as { wish: 'remind' | 'forward' | 'keep'; messages: string[] }
      wish(what, ids)
    },
  }
}

export function Area(props: Props) {
  const t = useT()
  const canvas = useSurface()
  const { frame, area, data, notices, calls, act } = props
  const talk = useTalk(props)
  const choosing = useChoosing(act, (chosen) => canvas.send('chosen', chosen))
  const [signs, setSigns] = useRemember('', 'signs')
  const heardBefore = useRef(props.relay?.count)
  useEffect(() => {
    if (!props.relay || props.relay.count === heardBefore.current) return
    if (props.part !== 'all' && isListed(props.relay.does) !== (props.part === 'list')) return
    if (TAKES_FOCUS.has(props.relay.does)) canvas.focus()
    canvas.send('do', props.relay.does)
  }, [props.relay?.count])
  const leaving = useLeaving(act, data ? [data.room.id, data.panel, data.at, data.thread?.root].join('|') : '')
  const answer = async ({ id, path, input, files }: Called) => {
    if (data) remember(path, input, data.head.drawn)
    const { ok, value, reason } = await act.ask<Outcome>(path as PostPath, input, files)
    canvas.send('answer', { id, ok, value: value ?? null, reason })
  }
  const heard: Heard = {
    ...talk,
    ...choosing.heard,
    remove: (said) => (data ? leaving.remove(data.room.id, String(said)) : undefined),
    undo: (said) => leaving.undo(String(said)),
    call: (said) => void answer(said as unknown as Called),
    say: (said) => act.say(String(said)),
    closed: (said) => closes(said === null ? null : String(said).split(',').filter(Boolean)),
    written: (said) => props.onWritten?.(String(said ?? '')),
    lookup: () => props.onLookup?.(),
    go: (said) => act.go(String(said)),
    station: (said) => props.onStation?.(String(said)),
    do: (said) => props.onRelay?.(String(said)),
    ring: () => (data ? void startCall(act, data.room.id) : undefined),
    sign: (said) => setSigns(withSign(signs, String(said))),
    channelIn: (said) => props.onKey('channelIn', String(said)),
    folder: (said) => props.onKey('folder', String(said)),
    shelf: (said) => props.onKey('shelf', String(said)),
    shelfWith: (said) => props.onKey('shelfWith', String(said)),
  }
  const all = data ? [...data.messages, ...(data.thread?.messages ?? [])] : []
  return <>{choosing.shown}<Surface name="talk" height="fill" autoFocus={data !== null && props.part !== 'list' && props.begins === undefined} label={data ? titleOf(data.room, t('room.nameless')) : calls ? t('nav.calls') : t(`nav.${area}`)} surface={canvas} data={{ ...deskOf(frame, area, data, t, notices, calls, props.current?.room ?? data?.room.id, props.part), leaving: leaving.ids, barred: props.barred, signs: quickOf(signs), part: props.part ?? 'all', current: props.current ?? { room: data?.room.id ?? '', at: data?.at ?? null }, begins: props.begins ?? null }} files={filesOf(all)} onMessage={({ type, data: said }) => heard[type]?.(said)} /></>
}
