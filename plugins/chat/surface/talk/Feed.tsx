import { useMemo, useState, type KeyboardEvent } from 'react'
import { dayOf, timeOf } from '../../page/shared/clock.ts'
import { isLocked, isSaid, linesOf, toldOf, type Line } from '../../page/shared/feed.ts'
import { pathOf } from '../../page/shared/rooms.ts'
import { useLink } from './context.ts'
import { Icon } from './icons.tsx'
import type { MessageView, Pending } from './link.ts'
import { Face } from './Face.tsx'
import { Fence } from './Fence.tsx'
import { Level, Message, type Around } from './Message.tsx'
import { Post } from './Post.tsx'
import { writeIn } from './ready.ts'
import { useScroll, type Start } from './useScroll.ts'
import { Words } from './Words.tsx'

type Props = { messages: MessageView[]; start: Start; fresh: string | null; pending: Pending[]; around: Around; hasOlder: boolean; hasNewer: boolean; label: string; foot?: string }

function Waiting({ pending }: { pending: Pending[] }) {
  const { data, t } = useLink()
  return pending.map((one) => (
    <article key={one.key} className={`message mine head pending${one.failed === '' ? '' : ' failed'}`}>
      <div className="gutter"><Face name={data.name} /></div>
      <div className="content">
        <header><b>{data.name}</b></header>
        <div className="bubble"><Level level={one.level} /><div className="words">{one.text === '' ? t('write.uploading') : <Words text={one.text} people={data.people} tags={data.tags} me={data.name} />}</div></div>
        {one.failed === '' ? null : <p className="problem" role="alert">{one.failed} <button type="button" className="link" onClick={one.again}>{t('write.again')}</button></p>}
      </div>
    </article>
  ))
}

const spoken = (text: string, told: { name: string; about: string; count: number }): string => text.replace('{name}', told.name).replace('{about}', told.about).replace('{count}', String(told.count))

function Happened({ line }: { line: Line }) {
  const { t, locale } = useLink()
  const [isOpen, setOpen] = useState(false)
  const { message, folded } = line
  const short = toldOf(folded).map((told) => spoken(t(told.key), told)).join(' · ')
  if (folded.length === 1) return <p className="happened" data-id={message.id}>{short} · {timeOf(message.at, locale)}</p>
  return (
    <div className="happened" data-id={message.id}>
      <button type="button" aria-expanded={isOpen} onClick={() => setOpen(!isOpen)}>{short} · {timeOf(message.at, locale)}<Icon name={isOpen ? 'down' : 'fold'} /></button>
      {isOpen ? <ul>{folded.map((one) => <li key={one.id}>{spoken(t(`event.${one.kind}`), { name: one.name, about: one.about, count: 1 })} · {timeOf(one.at, locale)}</li>)}</ul> : null}
    </div>
  )
}

function Unread({ line }: { line: Line }) {
  const { t, sealed: { marks, state } } = useLink()
  const isOpening = (state.stage === 'opening' || state.stage === 'ready') && line.folded.some((one) => marks.get(one.id) === 'waits')
  const told = t(isOpening ? 'sealed.opens' : line.folded.length === 1 ? 'sealed.unread.one' : 'sealed.unread.many').replace('{count}', String(line.folded.length))
  return <p className="happened" data-id={line.message.id}><Icon name="lock" /> {told}</p>
}

const DOUBTED = new Set<string | undefined>(['restored', 'repeated'])

function Doubt({ line, before }: { line: Line; before: Line | undefined }) {
  const { t, sealed: { marks } } = useLink()
  const mark = marks.get(line.message.id)
  if (!DOUBTED.has(mark) || (before && marks.get(before.message.id) === mark)) return null
  return <p className="happened"><Icon name="lock" /> {t(`sealed.mark.${mark}`)}</p>
}

function step(event: KeyboardEvent<HTMLElement>) {
  if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return
  const from = event.target instanceof HTMLElement ? event.target.closest('.message') : null
  if (event.target !== from && event.target !== event.currentTarget) return
  const all = [...event.currentTarget.querySelectorAll<HTMLElement>('.message[data-id]')]
  const at = all.findIndex((one) => one === from)
  const next = all[at < 0 ? all.length - 1 : at + (event.key === 'ArrowUp' ? -1 : 1)]
  event.preventDefault()
  if (next) next.focus()
  else if (event.key === 'ArrowDown') writeIn(document.querySelector<HTMLElement>('.composer .rich'))
}

export function Feed({ messages, start, fresh, pending, around, hasOlder, hasNewer, label, foot }: Props) {
  const { t, locale, tell, data } = useLink()
  const asPosts = data.posts && !around.inThread
  const lines = useMemo(() => linesOf(messages, fresh, asPosts, data.kind === 'direct', around.leaving), [messages, fresh, asPosts, data.kind, around.leaving])
  const ids = [...messages.map((message) => message.id), ...pending.map((one) => one.key)]
  const { box, onScroll, toEnd, away } = useScroll(ids, pending.length > 0 || messages.at(-1)?.mine === true, start, () => {
    if (hasOlder && !around.inThread && !around.plain) tell('older')
  })
  return (
    <div className="holder">
      <div ref={box} className="feed" role="log" aria-label={label} tabIndex={0} onScroll={onScroll} onKeyDown={step}>
        <div className="lines">
          {hasOlder ? (around.inThread ? <p className="happened">{t('thread.older')}</p> : <button type="button" className="link center" onClick={() => (around.plain ? tell('go', pathOf(data.room)) : tell('older'))}>{t(around.plain ? 'feed.whole' : 'feed.older')}</button>) : around.inThread ? null : <p className="begin">{t(data.kind === 'channel' ? 'feed.begin' : 'feed.beginDirect')}</p>}
          {lines.map((line, at) => (
            <div key={line.message.id} className={line.folded.some((one) => one.id === start.at) ? 'aimed' : undefined}>
              {line.day ? <div className="day"><span>{dayOf(line.message.at, locale)}</span></div> : null}
              {line.fresh ? <div className="fresh"><span>{t('feed.fresh')}</span></div> : null}
              <Doubt line={line} before={lines.slice(0, at).findLast((one) => isSaid(one.message))} />
              <Fence instead={<Unread line={line} />}>{isLocked(line.message) ? <Unread line={line} /> : !isSaid(line.message) ? <Happened line={line} /> : asPosts ? <Post line={line} around={around} /> : <Message line={line} around={around} />}</Fence>
            </div>
          ))}
          <Waiting pending={pending} />
          {hasNewer ? <button type="button" className="link center" onClick={() => tell('newer')}>{t('feed.newer')}</button> : null}
          {foot ? <p className="foot">{foot}</p> : null}
        </div>
      </div>
      {away || hasNewer ? <button type="button" className="newest" onClick={() => (hasNewer ? tell('newest') : toEnd())}><Icon name="down" /> {t('feed.newest')}</button> : null}
    </div>
  )
}
