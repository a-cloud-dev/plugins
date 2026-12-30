import { useEffect, useMemo, useState } from 'react'
import { draftBeside } from '../../page/shared/drafts.ts'
import { pathOf } from '../../page/shared/rooms.ts'
import { useLink, useRun } from './context.ts'
import { ChosenBar, useChoosing } from './Chosen.tsx'
import { Composer } from './Composer.tsx'
import { Feed } from './Feed.tsx'
import { Icon, Tool } from './icons.tsx'
import { useKeys } from './keys.ts'
import { isChannelRoom, type Pending, type Quote } from './link.ts'
import type { Around } from './Message.tsx'
import { readyToType, writeIn } from './ready.ts'
import { Before } from './Sealed.tsx'
import { Sought, useSought } from './Sought.tsx'
import { startedIn } from './started.ts'
import { useReading } from './useReading.ts'

function Told() {
  const { data, t } = useLink()
  const { typing } = data
  return typing.length === 0 ? null : <>{t(typing.length === 1 ? 'typing.one' : 'typing.many').replace('{names}', typing.slice(0, 3).join(', '))}</>
}

function usePending() {
  const { data } = useLink()
  const [pending, change] = useState<Pending[]>([])
  const known = new Set([...data.messages, ...(data.thread?.messages ?? [])].flatMap((message) => [message.key, message.id]).filter((key) => key !== ''))
  const isThere = (key: string) => data.encrypted && [...known].some((one) => one.endsWith(`-${key}`))
  const waiting = pending.filter((one) => !known.has(one.event) && !isThere(one.key) && !known.has(one.key) && !known.has(`${one.key}-0`))
  return { waiting, change }
}

type PaneProps = { around: Around; pending: ReturnType<typeof usePending>; quote: Quote | null; onQuote: (quote: Quote | null) => void; onEnd: () => void }

function Thread({ around, pending, quote, onQuote, onEnd }: PaneProps) {
  const { data, t, tell, barred } = useLink()
  const run = useRun()
  const { thread } = data
  if (thread === null) return null
  const last = thread.messages.findLast((message) => message.mine && message.kind === 'text')
  const follow = () => void run(`/c/${data.room}/follow`, { event: thread.root, on: !thread.following }, thread.following ? 'thread.unfollowed' : 'thread.followed')
  return (
    <section className="pane thread" aria-label={t('thread.title')}>
      {barred ? null : <header className="top">
        <h2>{t('thread.title')} <span className="quiet">{data.title}</span></h2>
        <Tool icon="bell" label={t(thread.following ? 'thread.unfollow' : 'thread.follow')} pressed={thread.following} onPress={follow} />
        <Tool icon="close" label={t('thread.close')} onPress={() => tell('thread', null)} />
      </header>}
      <Feed messages={thread.messages} start={{ at: null, fresh: null }} fresh={null} pending={pending.waiting.filter((one) => one.thread === thread.root)} around={around} hasOlder={thread.older !== null} hasNewer={false} label={t('thread.title')} />
      {around.chosen ? <ChosenBar ids={around.chosen} messages={thread.messages} onEnd={onEnd} /> : data.canSend ? <Composer key={thread.root} thread={thread.root} draft={thread.draft} quote={quote} onQuote={onQuote} onPending={pending.change} onEditLast={() => (last ? around.onEdit(last.id) : undefined)} placeholder={t('thread.answer')} /> : null}
    </section>
  )
}

function Pinned() {
  const { data, t, tell } = useLink()
  const { pin, pins, room } = data
  if (pin === null) return null
  return (
    <div className="pinned-line">
      <Icon name="pin" />
      <button type="button" className="to" aria-label={`${t('pin.is')}: ${pin.name}, ${pin.words}`} onClick={() => tell('go', pathOf(room, { at: pin.thread ?? pin.id, thread: pin.thread }))}><b>{pin.name}</b> {pin.words}</button>
      {pins > 1 ? <button type="button" className="link" onClick={() => tell('panel', 'pins')}>{t('pin.every').replace('{count}', String(pins))}</button> : null}
    </div>
  )
}

export function Room() {
  const { data, t, tell, call, leaving, barred, sealed } = useLink()
  const reading = useReading()
  const sought = useSought()
  const pending = usePending()
  const choosing = useChoosing()
  const [quote, setQuote] = useState<{ quote: Quote; inThread: boolean } | null>(null)
  const [editing, setEditing] = useState<string | null>(startedIn(data.room))
  const last = data.messages.findLast((message) => message.mine && message.kind === 'text')
  const common = useMemo(
    () => ({
      editing,
      leaving,
      onRemove: (message: { id: string }) => tell('remove', message.id),
      onUndo: (id: string) => tell('undo', id),
      onEdit: (id: string | null) => {
        setEditing(id)
        if (id === null) requestAnimationFrame(() => writeIn(document.querySelector<HTMLElement>('.composer .rich')))
      },
      onThread: (root: string) => tell('thread', root),
      onUnread: (message: { id: string }) => {
        reading.hold(message.id)
        void call(`/c/${data.room}/unread`, { event: message.id }).then(({ ok, reason }) => tell('say', ok ? t('unread.done') : reason))
      },
    }),
    [editing, leaving, data.room],
  )
  const main: Around = { ...common, inThread: false, chosen: choosing.of(false), onPick: (id) => choosing.pick(id, false), onQuote: (chosen) => setQuote({ quote: chosen, inThread: false }) }
  const side: Around = { ...common, inThread: true, chosen: choosing.of(true), onPick: (id) => choosing.pick(id, true), onQuote: (chosen) => setQuote({ quote: chosen, inThread: true }) }
  const lastOther = data.messages.findLast((message) => !message.mine && message.kind === 'text')
  useKeys({
    readAll: reading.readAll,
    answer: () => {
      if (!lastOther) return
      if (isChannelRoom(data)) tell('thread', lastOther.id)
      else main.onQuote({ event: lastOther.id, name: lastOther.name, words: lastOther.text.slice(0, 140), carries: false })
    },
  })
  useEffect(() => (data.at === null ? readyToType() : undefined), [])
  const waiting = pending.waiting.filter((one) => one.thread === null)
  const isAnswering = waiting.some((one) => one.failed === '')
  const isOver = data.thread !== null
  const isAsked = sealed.verdict === 'closed' || sealed.verdict === 'unsure'
  return (
    <div className={`room${isOver ? ' split' : ''}${data.posts ? ' posts' : isChannelRoom(data) ? '' : ' bubbles'}`}>
      <section className="pane main" aria-label={data.title}>
        <Pinned />
        {sought.query === null ? null : <Sought query={sought.query} onQuery={sought.setQuery} onClose={() => sought.setQuery(null)} />}
        <Feed messages={data.messages} start={{ at: data.at, fresh: reading.line }} fresh={isAnswering ? null : reading.line} pending={waiting} around={main} hasOlder={data.older !== null} hasNewer={data.newer !== null} label={data.title} />
        <p className="told" aria-live="polite"><Told /></p>
        {main.chosen ? <ChosenBar ids={main.chosen} messages={data.messages} onEnd={choosing.end} /> : data.canBegin || data.encrypted || isAsked ? <Before><Composer thread={null} draft={draftBeside(data.draft, waiting)} quote={quote && !quote.inThread ? quote.quote : null} onQuote={() => setQuote(null)} onPending={pending.change} onEditLast={() => (last ? setEditing(last.id) : undefined)} placeholder={t(data.posts ? 'post.write' : 'write.to').replace('{room}', data.title)} asPost={data.posts} /></Before> : <p className="closed">{t(data.shut ? 'room.shut' : data.canSend ? 'room.led' : 'room.readOnly')}</p>}
      </section>
      {isOver ? <Thread around={side} pending={pending} quote={quote?.inThread ? quote.quote : null} onQuote={() => setQuote(null)} onEnd={choosing.end} /> : null}
    </div>
  )
}
