import { useMemo, type KeyboardEvent } from 'react'
import { dayOf, timeOf } from '../../page/shared/clock.ts'
import { isSaid, linesOf } from '../../page/shared/feed.ts'
import { useLink } from './context.ts'
import { Icon } from './icons.tsx'
import type { MessageView, Pending } from './link.ts'
import { Face, Message, type Around } from './Message.tsx'
import { useScroll, type Start } from './useScroll.ts'
import { Words } from './Words.tsx'

type Props = { messages: MessageView[]; start: Start; fresh: string | null; pending: Pending[]; around: Around; hasOlder: boolean; hasNewer: boolean; label: string; foot?: string }

function Waiting({ pending }: { pending: Pending[] }) {
  const { data, t } = useLink()
  return pending.map((one) => (
    <article key={one.key} className={`message head pending${one.failed === '' ? '' : ' failed'}`}>
      <div className="gutter"><Face name={data.name} /></div>
      <div className="content">
        <header><b>{data.name}</b></header>
        <div className="words">{one.text === '' ? t('write.uploading') : <Words text={one.text} people={data.people} me={data.name} />}</div>
        {one.failed === '' ? null : <p className="problem" role="alert">{one.failed} <button type="button" className="link" onClick={one.again}>{t('write.again')}</button></p>}
      </div>
    </article>
  ))
}

function Happened({ message }: { message: MessageView }) {
  const { t, locale } = useLink()
  return <p className="happened" data-id={message.id}>{t(`event.${message.kind}`).replace('{name}', message.name).replace('{about}', message.about)} · {timeOf(message.at, locale)}</p>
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
  else if (event.key === 'ArrowDown') document.querySelector<HTMLElement>('.composer textarea')?.focus()
}

export function Feed({ messages, start, fresh, pending, around, hasOlder, hasNewer, label, foot }: Props) {
  const { t, locale, tell, data } = useLink()
  const lines = useMemo(() => linesOf(messages, fresh), [messages, fresh])
  const ids = [...messages.map((message) => message.id), ...pending.map((one) => one.key)]
  const { box, onScroll, toEnd, away } = useScroll(ids, pending.length > 0 || messages.at(-1)?.mine === true, start, () => {
    if (hasOlder && !around.inThread) tell('older')
  })
  return (
    <div className="holder">
      <div ref={box} className="feed" role="log" aria-label={label} tabIndex={0} onScroll={onScroll} onKeyDown={step}>
        <div className="lines">
          {hasOlder ? (around.inThread ? <p className="happened">{t('thread.older')}</p> : <button type="button" className="link center" onClick={() => tell('older')}>{t('feed.older')}</button>) : around.inThread ? null : <p className="begin">{t(data.direct ? 'feed.beginDirect' : 'feed.begin')}</p>}
          {lines.map((line) => (
            <div key={line.message.id} className={line.message.id === start.at ? 'aimed' : undefined}>
              {line.day ? <div className="day"><span>{dayOf(line.message.at, locale)}</span></div> : null}
              {line.fresh ? <div className="fresh"><span>{t('feed.fresh')}</span></div> : null}
              {isSaid(line.message) ? <Message line={line} around={around} /> : <Happened message={line.message} />}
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
