import { Button, Callout, Empty, Hotkey, IconButton, RichText, Row, SidePanel, Stack, Text, WhenVisible, useEffect, useRef, useState, useT, useVisit } from '@a-cloud/ui'
import { Shortcuts } from '../dialogs/Shortcuts.tsx'
import { StatusDialog } from '../dialogs/StatusDialog.tsx'
import { post, type MessageView, type Quote, type RoomHead, type Talk as Data } from '../generated.ts'
import { Composer, type Pending } from '../room/Composer.tsx'
import { Details } from '../room/Details.tsx'
import { Feed } from '../room/Feed.tsx'
import { Header } from '../room/Header.tsx'
import type { Doing, Wish } from '../room/Message.tsx'
import { Wishes, type Wished } from '../room/Wishes.tsx'
import { useAct, type Act, type Outcome } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import { freshFrom } from '../shared/feed.ts'
import { isChannel, pathOf, titleOf } from '../shared/rooms.ts'

const MOST_PAGES = 5

function usePending(act: Act, room: string, shown: MessageView[]) {
  const [pending, setPending] = useState<Pending[]>([])
  const known = new Set(shown.map((message) => message.key).filter((key) => key !== ''))
  const add = (one: Pending) => setPending((before) => [...before, one])
  const settle = (key: string, failed: string | null) => setPending((before) => (failed === null ? before.filter((one) => one.key !== key) : before.map((one) => (one.key === key ? { ...one, failed } : one))))
  const again = async (one: Pending) => {
    setPending((before) => before.map((other) => (other.key === one.key ? { ...other, failed: '' } : other)))
    const { ok, reason } = await act.ask<Outcome>(post(`/c/${room}/say`), { text: one.text, thread: one.thread, quote: one.quote, key: one.key })
    settle(one.key, ok ? null : reason)
  }
  return { waiting: pending.filter((one) => !known.has(one.key)), add, settle, again }
}

function useReading(data: Data, act: Act) {
  const { head, room, messages, thread, newer } = data
  const [line] = useState(() => ({ fresh: freshFrom(messages, head.read_up_to, head.flagged, room.unread) }))
  const [held, hold] = useState<string | null>(null)
  const sent = useRef('')
  const last = head.latest
  useEffect(() => {
    if (last === null || newer !== null || held !== null || (room.unread === 0 && head.flagged === null) || sent.current === last) return
    sent.current = last
    void act.ask(post(`/c/${room.id}/seen`), { event: last })
  }, [last, room.unread, newer, held])
  const answers = thread?.messages[0]?.replies ?? 0
  useEffect(() => {
    const end = thread?.messages.at(-1)
    if (thread && end) void act.ask(post(`/c/${room.id}/seen`), { event: end.id, root: thread.root, replies: answers })
  }, [thread?.root, answers])
  return { fresh: held ?? line.fresh, hold }
}

function Waiting({ pending }: { pending: ReturnType<typeof usePending> }) {
  const t = useT()
  return (
    <>
      {pending.waiting.map((one) => (
        <Row key={one.key} gap={2} wrap>
          <Text tone="subtle">{one.text}</Text>
          {one.failed === '' ? null : <Text tone="danger" size="small">{one.failed}</Text>}
          {one.failed === '' ? null : <Button onPress={() => void pending.again(one)}>{t('write.again')}</Button>}
        </Row>
      ))}
    </>
  )
}

function Invited({ data, act }: { data: Data; act: Act }) {
  const t = useT()
  const at = `/c/${data.room.id}` as const
  const refuse = async () => {
    if (await act.run(post(`${at}/leave`))) act.go('/')
  }
  const accept = async () => {
    if (await act.run(post(`${at}/join`))) act.go(`/c/${data.room.id}`)
  }
  return (
    <Empty icon="inbox" title={t('invite.title').replace('{room}', titleOf(data.room, t('room.nameless')))} body={data.head.topic || t('invite.about')}>
      <Button variant="filled" onPress={() => void accept()}>{t('invite.accept')}</Button>
      <Button onPress={() => void refuse()}>{t('invite.refuse')}</Button>
    </Empty>
  )
}

function Asked({ head, act }: { head: RoomHead; act: Act }) {
  const t = useT()
  const answer = (person: string, welcome: boolean) => void act.run(post(`/c/${head.id}/wishes`), { person, welcome })
  return (
    <>
      {head.wishes.map((wish) => (
        <Callout key={wish.person} tone="info">
          <Row gap={2} wrap>
            <Text>{t('wish.asked').replace('{name}', wish.name)}</Text>
            <Button variant="filled" onPress={() => answer(wish.person, true)}>{t('wish.yes')}</Button>
            <Button onPress={() => answer(wish.person, false)}>{t('wish.no')}</Button>
          </Row>
        </Callout>
      ))}
    </>
  )
}

function Bookmarks({ head }: { head: RoomHead }) {
  const t = useT()
  if (head.bookmarks.length === 0) return null
  const content = head.bookmarks.slice(0, 12).flatMap((mark, at) => [...(at === 0 ? [] : [{ type: 'text', text: '   ·   ' }]), { type: 'text', text: mark.title, marks: [{ type: 'link', attrs: { href: mark.address } }] }])
  return <RichText label={t('bookmark.all')} readOnly value={{ type: 'doc', content: [{ type: 'paragraph', content }] }} />
}

function Told({ typing, seen, messages }: Pick<Data, 'typing' | 'seen' | 'messages'>) {
  const t = useT()
  const last = messages.at(-1)
  if (typing.length > 0) return <Text tone="muted" size="small">{t(typing.length === 1 ? 'typing.one' : 'typing.many').replace('{names}', typing.slice(0, 3).join(', '))}</Text>
  const readers = last?.mine ? seen.filter((one) => one.event === last.id).map((one) => one.name) : []
  return readers.length > 0 ? <Text tone="subtle" size="small">{`${t('seen.by')} ${readers.slice(0, 5).join(', ')}${readers.length > 5 ? ' …' : ''}`}</Text> : null
}

export function Talk(data: Data) {
  const t = useT()
  const visit = useVisit()
  const act = useAct()
  const { frame, room, head, messages, thread, older, newer, panel } = data
  const [wished, wish] = useState<Wished>(null)
  const [quote, setQuote] = useState<Quote | null>(null)
  const [local, setLocal] = useState<'status' | 'shortcuts' | null>(null)
  const [pages, setPages] = useState(1)
  const reading = useReading(data, act)
  const pending = usePending(act, room.id, [...messages, ...(thread?.messages ?? [])])
  const names = head.members.filter((member) => member.membership === 'join').map((member) => member.name)
  const title = titleOf(room, t('room.nameless'))
  const open = (more: { thread?: string | null; panel?: string | null; pages?: number }) => void visit('get', pathOf(room.id, { at: data.at, pages: pages > 1 ? pages : undefined, ...more }), undefined, { background: true })
  const earlier = () => {
    if (older === null) return
    if (data.at === null && newer === null && pages < MOST_PAGES) {
      setPages(pages + 1)
      open({ thread: thread?.root, panel, pages: pages + 1 })
    } else void visit('get', pathOf(room.id, { before: older }))
  }
  const onWish = (what: Wish, message: MessageView) => {
    if (what === 'quote') setQuote({ event: message.id, name: message.name, words: message.text.slice(0, 140) })
    else if (what === 'unread') {
      reading.hold(message.id)
      void act.run(post(`/c/${room.id}/unread`), { event: message.id }, t('unread.done'))
    } else wish({ wish: what, message })
  }
  const doing: Doing = { act, me: frame.me, names, canSend: head.can_send, canManage: head.can_manage, inThread: false, onThread: (root) => open({ thread: root }), onWish }
  const composing = { room, people: names.filter((name) => name !== frame.name), channels: frame.rooms.filter(isChannel).map((one) => one.name), act, onSend: pending.add, onSettle: pending.settle, onLocal: setLocal }
  const mainPending = { ...pending, waiting: pending.waiting.filter((one) => one.thread === null) }
  const threadPending = { ...pending, waiting: pending.waiting.filter((one) => one.thread !== null) }
  if (room.invited) return <Frame title={title} frame={frame} at="room" room={room.id} act={act}><Invited data={data} act={act} /></Frame>
  return (
    <Frame title={title} frame={frame} at="room" room={room.id} act={act}>
      <Header frame={frame} room={room} head={head} panel={panel} pins={data.pins.length} act={act} onPanel={(next) => open({ panel: next })} />
      <Bookmarks head={head} />
      <Asked head={head} act={act} />
      {older === null ? null : <WhenVisible key={older} onVisible={earlier}><Button onPress={earlier}>{t('feed.older')}</Button></WhenVisible>}
      <Feed messages={messages} freshFrom={reading.fresh} at={data.at} doing={doing} />
      <Waiting pending={mainPending} />
      {newer === null ? null : (
        <Row gap={2}>
          <Button onPress={() => void visit('get', pathOf(room.id, { after: newer }))}>{t('feed.newer')}</Button>
          <Button variant="filled" onPress={() => void visit('get', pathOf(room.id))}>{t('feed.newest')}</Button>
        </Row>
      )}
      <Told typing={data.typing} seen={data.seen} messages={messages} />
      {head.can_send ? <Composer {...composing} thread={null} draft={head.draft} quote={thread ? null : quote} onQuote={setQuote} placeholder={t('write.to').replace('{room}', title)} /> : <Callout tone="info">{t(room.encrypted ? 'room.encrypted' : 'room.readOnly')}</Callout>}
      {thread ? (
        <SidePanel key={thread.root} label={t('thread.title')} onClose={() => open({})}>
          <Row gap={2}>
            <Text tone="muted" size="small">{title}</Text>
            <IconButton icon="bell" label={t(thread.following ? 'thread.unfollow' : 'thread.follow')} pressed={thread.following} onPress={() => void act.run(post(`/c/${room.id}/follow`), { event: thread.root, on: !thread.following }, t(thread.following ? 'thread.unfollowed' : 'thread.followed'))} />
          </Row>
          {thread.older === null ? null : <Text tone="muted" size="small">{t('thread.older')}</Text>}
          <Feed messages={thread.messages} freshFrom={null} doing={{ ...doing, inThread: true }} />
          <Waiting pending={threadPending} />
          {head.can_send ? <Stack><Composer {...composing} thread={thread.root} draft={thread.draft} quote={quote} onQuote={setQuote} placeholder={t('thread.answer')} /></Stack> : null}
        </SidePanel>
      ) : panel ? <Details room={room} head={head} pins={data.pins} me={frame.me} panel={panel} act={act} onClose={() => open({})} /> : null}
      <Hotkey keys="escape" label={t('keys.read')} onPress={() => (thread || panel ? open({}) : head.latest ? void act.ask(post(`/c/${room.id}/seen`), { event: head.latest }) : undefined)} />
      <Wishes wished={wished} frame={frame} act={act} onClose={() => wish(null)} />
      {local === 'status' ? <StatusDialog status={frame.status} act={act} onClose={() => setLocal(null)} /> : null}
      {local === 'shortcuts' ? <Shortcuts onClose={() => setLocal(null)} /> : null}
    </Frame>
  )
}

