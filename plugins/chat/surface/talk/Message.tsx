import { nameOf } from '../../page/shared/carried.ts'
import type { SurfaceAnchor } from '@a-cloud/ui/surface'
import { memo, useRef, useState, type KeyboardEvent, type MouseEvent } from 'react'
import { timeOf } from '../../page/shared/clock.ts'
import { withEmoji } from '../../page/shared/emoji.ts'
import { subjectOf, withSubject, type Line } from '../../page/shared/feed.ts'
import { pathOf } from '../../page/shared/rooms.ts'
import { Attached } from './Attached.tsx'
import { useCopy, useHold, useLink, useMenu, useRun } from './context.ts'
import { newLine } from './editor.ts'
import { carrying, isSilent, linkOf, MESSAGE_KEYS, messageEntries } from './entries.ts'
import { dropStarted, keepStarted, startedText } from './started.ts'
import { Face } from './Face.tsx'
import { Icon, Tool } from './icons.tsx'
import { readableOf } from './markup.ts'
import { reached } from './reached.ts'
import { keepFocus } from './ready.ts'
import { isChannelRoom, newKey, type MessageView, type Quote } from './link.ts'
import { Poll } from './Poll.tsx'
import { RichField } from './RichField.tsx'
import { Words } from './Words.tsx'

export type Around = { inThread: boolean; plain?: boolean; editing: string | null; onEdit: (id: string | null) => void; onThread: (root: string) => void; onQuote: (quote: Quote) => void; onUnread: (message: MessageView) => void; leaving: string[]; onRemove: (message: MessageView) => void; onUndo: (id: string) => void; chosen: string[] | null; onPick: (id: string) => void }

function useDoings(message: MessageView, around: Around) {
  const { data, wish, tell, t, addressOf } = useLink()
  const run = useRun()
  const copy = useCopy()
  const at = `/c/${message.room}`
  const items = messageEntries(message, { canSend: data.canSend, canBegin: data.canBegin, canManage: data.canManage, inChannel: isChannelRoom(data), inThread: around.inThread, isSealed: data.encrypted }, t)
  const react = (reaction: string) => {
    void run(`${at}/react`, { event: message.id, reaction, key: newKey() })
    if (!message.reactions.some((given) => given.key === reaction && given.mine !== null)) tell('sign', reaction)
  }
  const choose = (id: string) => {
    if (!items.some((one) => one.id === id)) return
    if (id === 'thread') around.onThread(message.thread ?? message.id)
    else if (id === 'edit') around.onEdit(message.id)
    else if (id === 'unread') around.onUnread(message)
    else if (id === 'quote') around.onQuote({ event: message.id, name: message.name, words: message.text.slice(0, 140) || (message.file ? nameOf(message.file, t) : ''), carries: false })
    else if (id === 'save') void run(`${at}/save`, { event: message.id, on: !message.saved }, message.saved ? 'save.off' : 'save.on')
    else if (id === 'pin') void run(`${at}/pin`, { event: message.id, on: !message.pinned }, message.pinned ? 'pin.off' : 'pin.on')
    else if (id === 'link') copy(addressOf(linkOf(message)))
    else if (id === 'copy') copy(readableOf(message.text))
    else if (id === 'delete') around.onRemove(message)
    else if (id === 'remind' || id === 'forward' || id === 'keep') wish(id, [message])
    else if (id === 'choose') around.onPick(message.id)
  }
  const menuItems = () => carrying(items, message)
  return { items, react, choose, menuItems }
}

type Doings = ReturnType<typeof useDoings>

function useOpening({ react, choose, menuItems }: Doings) {
  const { emoji, t } = useLink()
  const menu = useMenu()
  const [isOpen, setOpen] = useState(false)
  const during = (asked: Promise<void>) => {
    setOpen(true)
    void asked.finally(() => setOpen(false))
  }
  const pick = async (at: SurfaceAnchor) => {
    const sign = await emoji({ at })
    if (sign !== null) react(sign)
  }
  const openPicker = (at: SurfaceAnchor) => during(pick(at))
  const openMenu = (at: SurfaceAnchor) => {
    const chosen = (id: string) => (id === 'react' ? openPicker(at) : id === 'copy' || id === 'link' ? undefined : choose(id))
    during(menu(t('message.more'), menuItems(), at, chosen))
  }
  return { isOpen, openPicker, openMenu }
}

function Toolbar({ doings, opening }: { doings: Doings; opening: ReturnType<typeof useOpening> }) {
  const { t, data, signs } = useLink()
  const can = (id: string) => doings.items.some((one) => one.id === id)
  return (
    <div className="toolbar" role="toolbar" onMouseDown={keepFocus} aria-label={t('message.more')} data-opened={opening.isOpen}>
      {data.canSend ? signs.map((sign) => <button key={sign} type="button" className="tool quick" tabIndex={-1} title={t('react.with').replace('{sign}', sign)} aria-label={t('react.with').replace('{sign}', sign)} onClick={() => doings.react(sign)}>{sign}</button>) : null}
      {data.canSend ? <Tool icon="smile" label={t('react.more')} tabbable={false} opens onPress={(event) => opening.openPicker(event.currentTarget)} /> : null}
      {can('thread') ? <Tool icon="answer" label={t('thread.answer')} tabbable={false} onPress={() => doings.choose('thread')} /> : null}
      {can('quote') && !isChannelRoom(data) ? <Tool icon="answer" label={t('quote.answer')} tabbable={false} onPress={() => doings.choose('quote')} /> : null}
      <Tool icon="more" label={t('message.more')} tabbable={false} opens onPress={(event) => opening.openMenu(event.currentTarget)} />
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
  const { t, data, tell, sealed } = useLink()
  const { origin } = message
  const mark = sealed.marks.get(message.id)
  if (isSilent(message)) return <p className="quiet">{t('message.deleted')}</p>
  if (message.poll) return <Poll message={message} poll={message.poll} />
  const { subject, rest } = isChannelRoom(data) ? subjectOf(message.text) : { subject: '', rest: message.text }
  return (
    <>
      {mark === 'nobody' || mark === 'open' ? <p className="level important"><Icon name="important" /> {t(`sealed.mark.${mark}`).replace('{name}', message.name)}</p> : null}
      {subject === '' ? null : <h2 className="subject">{subject}</h2>}
      {message.quote ? <div className="quoted"><b>{message.quote.name}</b> {message.quote.words || t(message.quote.carries ? 'files.file' : 'message.deleted')}</div> : null}
      {message.text === '' ? null : <div className={`words${message.kind === 'emote' ? ' emote' : ''}`}><Words text={rest} people={data.people} tags={data.tags} me={data.name} />{message.edited || sealed.stale.has(message.id) ? <span className="quiet small"> {t(message.edited ? 'message.edited' : 'message.stale')}</span> : null}</div>}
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

const isOnWords = (target: EventTarget): boolean => getSelection()?.isCollapsed === false || (target instanceof Element && target.closest('a') !== null)

export const Message = memo(function Message({ line, around }: { line: Line; around: Around }) {
  const { t, locale, data } = useLink()
  const { message, head } = line
  const doings = useDoings(message, around)
  const opening = useOpening(doings)
  const place = useRef<HTMLElement>(null)
  const anchor = (): Element => place.current?.querySelector('.bubble') ?? document.body
  const isLeaving = around.leaving.includes(message.id)
  const isQuiet = isLeaving || isSilent(message)
  const time = timeOf(message.at, locale)
  const isPicked = around.chosen?.includes(message.id) === true
  const canPick = around.chosen !== null && !isQuiet
  const onPick = (event: MouseEvent) => {
    if (!canPick) return
    if (!(event.target instanceof HTMLInputElement)) event.preventDefault()
    event.stopPropagation()
    around.onPick(message.id)
  }
  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    if (event.target !== event.currentTarget || event.ctrlKey || event.metaKey || event.altKey || isQuiet || around.plain || !reached.byKeys()) return
    const does = MESSAGE_KEYS[event.key]
    if (does === undefined && event.key !== 'Enter') return
    event.preventDefault()
    event.stopPropagation()
    if (does === undefined) opening.openMenu(anchor())
    else if (does === 'react') opening.openPicker(anchor())
    else doings.choose(does)
  }
  const isAtRest = !isQuiet && !around.plain && !canPick && around.editing !== message.id
  const onContextMenu = (event: MouseEvent) => {
    if (!isAtRest || isOnWords(event.target)) return
    event.preventDefault()
    if (matchMedia('(pointer: coarse)').matches) return
    opening.openMenu(event.clientX || event.clientY ? event.nativeEvent : anchor())
  }
  useHold(place, () => (isAtRest ? opening.openMenu(anchor()) : undefined))
  return (
    <article ref={place} className={`message${message.mine ? ' mine' : ''}${head ? ' head' : ''}${message.saved ? ' saved' : ''}${message.pinned ? ' pinned' : ''}${message.to_me ? ' to-me' : ''}${message.level === 'announcement' ? ' announced' : ''}${canPick ? ' picking' : ''}${isPicked ? ' picked' : ''}`} data-id={message.id} tabIndex={-1} aria-label={`${message.name}, ${time}`} onKeyDown={onKeyDown} onContextMenu={onContextMenu} onClickCapture={onPick}>
      {canPick ? <input type="checkbox" className="pick" checked={isPicked} readOnly aria-label={`${t('choose.one')}: ${message.name}, ${time}`} /> : null}
      {message.pinned || message.saved ? <div className="marks"><Icon name={message.pinned ? 'pin' : 'save'} /> {t(message.pinned ? 'pin.is' : 'save.is')}</div> : null}
      <div className="gutter">{head ? <Face name={message.name} /> : <time dateTime={message.at}>{time}</time>}</div>
      <div className="content">
        {head ? <header><b>{message.name}</b> <time dateTime={message.at}>{time}</time></header> : null}
        <div className="bubble">
          {isQuiet ? null : <Level level={message.level} />}
          {isLeaving ? <Leaving onUndo={() => around.onUndo(message.id)} /> : around.editing === message.id ? <Editing message={message} onClose={() => around.onEdit(null)} /> : <Body message={message} />}
          {isAtRest ? <Toolbar doings={doings} opening={opening} /> : null}
        </div>
        {isQuiet ? null : <Reactions message={message} onReact={doings.react} />}
        {isLeaving ? null : <ReadBy message={message} />}
        {message.replies > 0 && !around.inThread && !data.posts ? <button type="button" className="replies" onClick={() => around.onThread(message.id)}><Icon name="thread" /> {t(message.replies === 1 ? 'thread.one' : 'thread.many').replace('{count}', String(message.replies))}</button> : null}
      </div>
    </article>
  )
})
