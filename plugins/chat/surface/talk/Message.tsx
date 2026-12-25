import { memo, useRef, useState, type KeyboardEvent, type MouseEvent } from 'react'
import { timeOf } from '../../page/shared/clock.ts'
import { QUICK, withEmoji } from '../../page/shared/emoji.ts'
import { subjectOf, withSubject, type Line } from '../../page/shared/feed.ts'
import { pathOf } from '../../page/shared/rooms.ts'
import { Attached } from './Attached.tsx'
import { useLink, useRun } from './context.ts'
import { Emoji } from './Emoji.tsx'
import { newLine } from './editor.ts'
import { dropStarted, keepStarted, startedText } from './started.ts'
import { Face } from './Face.tsx'
import { Icon, Tool } from './icons.tsx'
import { isChannelRoom, newKey, type MessageView, type Quote } from './link.ts'
import { Poll } from './Poll.tsx'
import { Choices, type Choice } from './Popup.tsx'
import { RichField } from './RichField.tsx'
import { Words } from './Words.tsx'

export type Around = { inThread: boolean; editing: string | null; onEdit: (id: string | null) => void; onThread: (root: string) => void; onQuote: (quote: Quote) => void; onUnread: (message: MessageView) => void; leaving: string[]; onRemove: (message: MessageView) => void; onUndo: (id: string) => void; chosen: string[] | null; onPick: (id: string) => void }

function choicesFor(message: MessageView, canThread: boolean): (Choice & { does: string; only?: boolean })[] {
  const isMine = message.mine && message.file === null && message.poll === null
  return [
    { id: 'thread', does: 'thread.answer', label: '', keys: 'T', only: canThread },
    { id: 'quote', does: 'quote.answer', label: '', keys: 'Q' },
    { id: 'forward', does: 'forward', label: '', keys: 'F' },
    { id: 'choose', does: 'choose.do', label: '', keys: 'X' },
    { id: 'save', does: message.saved ? 'save.undo' : 'save.do', label: '', keys: 'A', apart: true },
    { id: 'remind', does: 'remind.do', label: '', keys: 'M' },
    { id: 'unread', does: 'unread.do', label: '', keys: 'U' },
    { id: 'pin', does: message.pinned ? 'pin.undo' : 'pin.do', label: '', keys: 'P', apart: true },
    { id: 'link', does: 'message.link', label: '', keys: 'L' },
    { id: 'copy', does: 'message.copy', label: '', keys: 'C' },
    { id: 'edit', does: 'message.edit', label: '', keys: 'E', apart: true, only: isMine },
    { id: 'delete', does: 'message.delete', label: '', keys: 'Del', danger: true, apart: !isMine },
  ]
}

const NEED_WRITING = new Set(['thread', 'edit'])
const NEED_BEGINNING = new Set(['quote', 'pin'])

function useDoings(message: MessageView, around: Around) {
  const { data, wish, tell, t, addressOf } = useLink()
  const run = useRun()
  const at = `/c/${message.room}`
  const items = choicesFor(message, isChannelRoom(data) && !around.inThread)
    .filter((one) => one.only !== false && (data.canSend || !NEED_WRITING.has(one.id)) && (data.canBegin || !NEED_BEGINNING.has(one.id)) && (one.id !== 'delete' || message.mine || data.canManage))
    .map(({ does, only: _, ...one }) => ({ ...one, label: t(does) }))
  const react = (reaction: string) => void run(`${at}/react`, { event: message.id, reaction, key: newKey() })
  const copy = (text: string) => void navigator.clipboard.writeText(text).then(() => tell('say', t('message.copied')))
  const choose = (id: string) => {
    if (!items.some((one) => one.id === id)) return
    if (id === 'thread') around.onThread(message.thread ?? message.id)
    else if (id === 'edit') around.onEdit(message.id)
    else if (id === 'unread') around.onUnread(message)
    else if (id === 'quote') around.onQuote({ event: message.id, name: message.name, words: message.text.slice(0, 140) })
    else if (id === 'save') void run(`${at}/save`, { event: message.id, on: !message.saved }, message.saved ? 'save.off' : 'save.on')
    else if (id === 'pin') void run(`${at}/pin`, { event: message.id, on: !message.pinned }, message.pinned ? 'pin.off' : 'pin.on')
    else if (id === 'link') copy(addressOf(pathOf(message.room, { at: message.thread ?? message.id, thread: message.thread })))
    else if (id === 'copy') copy(message.text)
    else if (id === 'delete') around.onRemove(message)
    else if (id === 'remind' || id === 'forward') wish(id, [message])
    else if (id === 'choose') around.onPick(message.id)
  }
  return { items, react, choose }
}

function Toolbar({ message, doings, opened, setOpened }: { message: MessageView; doings: ReturnType<typeof useDoings>; opened: Opened; setOpened: (opened: Opened) => void }) {
  const { t, data } = useLink()
  const bar = useRef<HTMLDivElement>(null)
  const can = (id: string) => doings.items.some((one) => one.id === id)
  const stay = (event: MouseEvent) => {
    if (event.target instanceof Element && !event.target.closest('.popup')) event.preventDefault()
  }
  return (
    <div ref={bar} className="toolbar" role="toolbar" onMouseDown={stay} aria-label={t('message.more')} data-opened={opened !== null}>
      {data.canSend ? QUICK.slice(0, 3).map((sign) => <button key={sign} type="button" className="tool quick" tabIndex={-1} title={t(`react.${QUICK.indexOf(sign)}`)} aria-label={t(`react.${QUICK.indexOf(sign)}`)} onClick={() => doings.react(sign)}>{sign}</button>) : null}
      {data.canSend ? <Tool icon="smile" label={t('react.more')} tabbable={false} expanded={opened === 'emoji'} onPress={() => setOpened('emoji')} /> : null}
      {can('thread') ? <Tool icon="answer" label={t('thread.answer')} tabbable={false} onPress={() => doings.choose('thread')} /> : null}
      {can('quote') && !isChannelRoom(data) ? <Tool icon="answer" label={t('quote.answer')} tabbable={false} onPress={() => doings.choose('quote')} /> : null}
      <Tool icon="more" label={t('message.more')} tabbable={false} expanded={opened === 'menu'} onPress={() => setOpened('menu')} />
      {opened === 'menu' ? <Choices anchor={bar} label={t('message.more')} items={doings.items} onChoose={doings.choose} onClose={() => setOpened(null)} /> : null}
      {opened === 'emoji' ? <Emoji anchor={bar} onChoose={doings.react} onClose={() => setOpened(null)} /> : null}
    </div>
  )
}

function Reactions({ message, onReact }: { message: MessageView; onReact: (sign: string) => void }) {
  if (message.reactions.length === 0) return null
  return (
    <div className="reactions">
      {message.reactions.map((given) => (
        <button key={given.key} type="button" className="reaction" aria-pressed={given.mine !== null} title={given.names.join(', ')} aria-label={`${given.key} ${given.count}: ${given.names.join(', ')}`} onClick={() => onReact(given.key)}>
          <span>{given.key}</span>
          <b>{given.count}</b>
        </button>
      ))}
    </div>
  )
}

function Editing({ message, onClose }: { message: MessageView; onClose: () => void }) {
  const { t, call } = useLink()
  const { subject, rest } = subjectOf(message.text)
  const field = useRef<HTMLDivElement>(null)
  const [text, setText] = useState(startedText(message.id) ?? rest)
  const [problem, setProblem] = useState('')
  const write = (next: string) => {
    setText(next)
    keepStarted(message.id, message.room, next)
  }
  const close = () => {
    dropStarted(message.id)
    onClose()
  }
  const save = async () => {
    if (text.trim() === rest.trim()) return close()
    const { ok, reason } = await call(`/c/${message.room}/edit`, { event: message.id, text: withSubject(subject, withEmoji(text.trim())), key: newKey() })
    if (ok) close()
    else setProblem(reason)
  }
  const onKeyDown = (event: KeyboardEvent) => {
    event.stopPropagation()
    if (event.key === 'Escape') close()
    else if (event.key === 'Enter') {
      event.preventDefault()
      if (!event.shiftKey) void save()
      else if (field.current) newLine(field.current)
    }
  }
  return (
    <div className="editing">
      <RichField field={field} autoFocus label={t('message.edit')} value={text} onText={write} onKeyDown={onKeyDown} />
      {problem === '' ? null : <p className="problem" role="alert">{problem}</p>}
      <div className="row end">
        <button type="button" className="button" onClick={close}>{t('cancel')}</button>
        <button type="button" className="button strong" onClick={() => void save()}>{t('save')}</button>
      </div>
    </div>
  )
}

function Body({ message }: { message: MessageView }) {
  const { t, data, tell } = useLink()
  const { origin } = message
  if (message.kind === 'deleted' || message.kind === 'encrypted') return <p className="quiet">{t(`message.${message.kind}`)}</p>
  if (message.poll) return <Poll message={message} poll={message.poll} />
  const { subject, rest } = isChannelRoom(data) ? subjectOf(message.text) : { subject: '', rest: message.text }
  return (
    <>
      {subject === '' ? null : <h2 className="subject">{subject}</h2>}
      {message.quote ? <div className="quoted"><b>{message.quote.name}</b> {message.quote.words || t('message.deleted')}</div> : null}
      {message.text === '' ? null : <div className={`words${message.kind === 'emote' ? ' emote' : ''}`}><Words text={rest} people={data.people} tags={data.tags} me={data.name} />{message.edited ? <span className="quiet small"> {t('message.edited')}</span> : null}</div>}
      <Attached message={message} />
      {origin ? <button type="button" className="link small" onClick={() => tell('go', pathOf(origin.room, { at: origin.thread ?? origin.event, thread: origin.thread }))}>{t('forward.origin')}</button> : null}
    </>
  )
}

export function Level({ level }: { level: string }) {
  const { t } = useLink()
  if (level === '') return null
  return <p className={`level ${level}`}><Icon name="important" /> {t(`level.${level}`)}</p>
}

function Leaving({ onUndo }: { onUndo: () => void }) {
  const { t } = useLink()
  return <p className="leaving" role="status">{t('message.leaving')} <button type="button" className="link" onClick={onUndo}>{t('message.undo')}</button></p>
}

function ReadBy({ message }: { message: MessageView }) {
  const { data, t } = useLink()
  if (!message.mine || data.messages.at(-1)?.id !== message.id) return null
  const readers = data.seen.filter((one) => one.event === message.id).map((one) => one.name)
  const told = readers.length === 0 ? t('seen.sent') : `${t('seen.by')} ${readers.join(', ')}`
  return <span className={`read${readers.length > 0 ? ' by' : ''}`} role="img" title={told} aria-label={told}><Icon name={readers.length > 0 ? 'read' : 'check'} /></span>
}

type Opened = 'menu' | 'emoji' | null
const KEYS: Record<string, string> = { t: 'thread', f: 'forward', a: 'save', m: 'remind', u: 'unread', p: 'pin', l: 'link', c: 'copy', x: 'choose', e: 'edit', q: 'quote', Delete: 'delete', Backspace: 'delete' }

export const Message = memo(function Message({ line, around }: { line: Line; around: Around }) {
  const { t, locale, data } = useLink()
  const { message, head } = line
  const doings = useDoings(message, around)
  const [opened, setOpened] = useState<Opened>(null)
  const isLeaving = around.leaving.includes(message.id)
  const isQuiet = isLeaving || message.kind === 'deleted' || message.kind === 'encrypted'
  const time = timeOf(message.at, locale)
  const isPicked = around.chosen?.includes(message.id) === true
  const canPick = around.chosen !== null && !isQuiet
  const onPick = (event: MouseEvent) => {
    if (!canPick) return
    event.preventDefault()
    event.stopPropagation()
    around.onPick(message.id)
  }
  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    if (event.target !== event.currentTarget || event.ctrlKey || event.metaKey || event.altKey || isQuiet) return
    const does = KEYS[event.key]
    if (does === undefined && event.key !== 'r' && event.key !== 'Enter' && event.key !== 'ContextMenu') return
    event.preventDefault()
    event.stopPropagation()
    if (event.key === 'r') setOpened('emoji')
    else if (does === undefined) setOpened('menu')
    else doings.choose(does)
  }
  const onContextMenu = (event: MouseEvent) => {
    if (isQuiet || !matchMedia('(pointer: coarse)').matches) return
    event.preventDefault()
    setOpened('menu')
  }
  return (
    <article className={`message${message.mine ? ' mine' : ''}${head ? ' head' : ''}${message.saved ? ' saved' : ''}${message.pinned ? ' pinned' : ''}${message.to_me ? ' to-me' : ''}${message.level === 'announcement' ? ' announced' : ''}${canPick ? ' picking' : ''}${isPicked ? ' picked' : ''}`} data-id={message.id} tabIndex={-1} aria-label={`${message.name}, ${time}`} onKeyDown={onKeyDown} onContextMenu={onContextMenu} onClickCapture={onPick}>
      {canPick ? <input type="checkbox" className="pick" checked={isPicked} readOnly aria-label={`${t('choose.one')}: ${message.name}, ${time}`} /> : null}
      {message.pinned || message.saved ? <div className="marks"><Icon name={message.pinned ? 'pin' : 'save'} /> {t(message.pinned ? 'pin.is' : 'save.is')}</div> : null}
      <div className="gutter">{head ? <Face name={message.name} /> : <time dateTime={message.at}>{time}</time>}</div>
      <div className="content">
        {head ? <header><b>{message.name}</b> <time dateTime={message.at}>{time}</time></header> : null}
        <div className="bubble">
          {isQuiet ? null : <Level level={message.level} />}
          {isLeaving ? <Leaving onUndo={() => around.onUndo(message.id)} /> : around.editing === message.id ? <Editing message={message} onClose={() => around.onEdit(null)} /> : <Body message={message} />}
          {isQuiet || canPick || around.editing === message.id ? null : <Toolbar message={message} doings={doings} opened={opened} setOpened={setOpened} />}
        </div>
        {isQuiet ? null : <Reactions message={message} onReact={doings.react} />}
        {isLeaving ? null : <ReadBy message={message} />}
        {message.replies > 0 && !around.inThread && !data.posts ? <button type="button" className="replies" onClick={() => around.onThread(message.id)}><Icon name="thread" /> {t(message.replies === 1 ? 'thread.one' : 'thread.many').replace('{count}', String(message.replies))}</button> : null}
      </div>
    </article>
  )
})
