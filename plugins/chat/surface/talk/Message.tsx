import { memo, useRef, useState, type KeyboardEvent, type MouseEvent } from 'react'
import { timeOf } from '../../page/shared/clock.ts'
import { QUICK, withEmoji } from '../../page/shared/emoji.ts'
import type { Line } from '../../page/shared/feed.ts'
import { Attached } from './Attached.tsx'
import { useLink, useRun } from './context.ts'
import { Emoji } from './Emoji.tsx'
import { Icon, Tool } from './icons.tsx'
import { newKey, type MessageView, type Quote } from './link.ts'
import { Choices, type Choice } from './Popup.tsx'
import { Words } from './Words.tsx'

export type Around = { inThread: boolean; editing: string | null; onEdit: (id: string | null) => void; onThread: (root: string) => void; onQuote: (quote: Quote) => void; onUnread: (message: MessageView) => void }

const HUES = ['--signal-teal', '--signal-indigo', '--signal-green', '--signal-pink', '--signal-orange', '--signal-violet']
const hashOf = (name: string): number => [...name].reduce((sum, letter) => (Math.imul(sum, 33) ^ letter.charCodeAt(0)) >>> 0, 5381)
const hueOf = (name: string): string => HUES[(hashOf(name) >>> 7) % HUES.length] ?? '--primary'
const initials = (name: string): string => {
  const words = name.trim().split(/\s+/)
  return `${words[0]?.[0] ?? '?'}${words.length > 1 ? (words.at(-1)?.[0] ?? '') : ''}`.toUpperCase()
}

export const Face = ({ name }: { name: string }) => <span className="face" aria-hidden="true" style={{ '--hue': `var(${hueOf(name)})` } as object}>{initials(name)}</span>

function choicesFor(message: MessageView, inThread: boolean): (Choice & { does: string; only?: boolean })[] {
  const isMine = message.mine && message.file === null
  return [
    { id: 'thread', does: 'thread.answer', label: '', keys: 'T', only: !inThread },
    { id: 'quote', does: 'quote.answer', label: '' },
    { id: 'forward', does: 'forward', label: '', keys: 'F' },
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

const NEED_WRITING = new Set(['thread', 'quote', 'pin', 'edit'])

function useDoings(message: MessageView, around: Around) {
  const { data, wish, tell, t, addressOf } = useLink()
  const run = useRun()
  const at = `/c/${message.room}`
  const items = choicesFor(message, around.inThread)
    .filter((one) => one.only !== false && (data.canSend || !NEED_WRITING.has(one.id)) && (one.id !== 'delete' || message.mine || data.canManage))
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
    else if (id === 'link') copy(addressOf(message))
    else if (id === 'copy') copy(message.text)
    else if (id === 'remind' || id === 'forward' || id === 'delete') wish(id, message)
  }
  return { items, react, choose }
}

function Toolbar({ message, doings, opened, setOpened }: { message: MessageView; doings: ReturnType<typeof useDoings>; opened: Opened; setOpened: (opened: Opened) => void }) {
  const { t, data } = useLink()
  const bar = useRef<HTMLDivElement>(null)
  const can = (id: string) => doings.items.some((one) => one.id === id)
  return (
    <div ref={bar} className="toolbar" role="toolbar" aria-label={t('message.more')} data-opened={opened !== null}>
      {data.canSend ? QUICK.slice(0, 3).map((sign) => <button key={sign} type="button" className="tool quick" tabIndex={-1} title={t(`react.${QUICK.indexOf(sign)}`)} aria-label={t(`react.${QUICK.indexOf(sign)}`)} onClick={() => doings.react(sign)}>{sign}</button>) : null}
      {data.canSend ? <Tool icon="smile" label={t('react.more')} tabbable={false} expanded={opened === 'emoji'} onPress={() => setOpened('emoji')} /> : null}
      {can('thread') ? <Tool icon="thread" label={t('thread.answer')} tabbable={false} onPress={() => doings.choose('thread')} /> : null}
      <Tool icon="forward" label={t('forward')} tabbable={false} onPress={() => doings.choose('forward')} />
      <Tool icon="save" label={t(message.saved ? 'save.undo' : 'save.do')} pressed={message.saved} tabbable={false} onPress={() => doings.choose('save')} />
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
  const [text, setText] = useState(message.text)
  const [problem, setProblem] = useState('')
  const save = async () => {
    if (text.trim() === message.text.trim()) return onClose()
    const { ok, reason } = await call(`/c/${message.room}/edit`, { event: message.id, text: withEmoji(text.trim()), key: newKey() })
    if (ok) onClose()
    else setProblem(reason)
  }
  const onKeyDown = (event: KeyboardEvent) => {
    event.stopPropagation()
    if (event.key === 'Escape') onClose()
    else if (event.key === 'Enter' && !event.shiftKey && !event.nativeEvent.isComposing) {
      event.preventDefault()
      void save()
    }
  }
  return (
    <div className="editing">
      <textarea autoFocus aria-label={t('message.edit')} value={text} onFocus={(event) => event.target.setSelectionRange(text.length, text.length)} onChange={(event) => setText(event.target.value)} onKeyDown={onKeyDown} />
      {problem === '' ? null : <p className="problem" role="alert">{problem}</p>}
      <div className="row end">
        <button type="button" className="button" onClick={onClose}>{t('cancel')}</button>
        <button type="button" className="button strong" onClick={() => void save()}>{t('save')}</button>
      </div>
    </div>
  )
}

function Body({ message, doings }: { message: MessageView; doings: ReturnType<typeof useDoings> }) {
  const { t, data } = useLink()
  if (message.kind === 'deleted' || message.kind === 'encrypted') return <p className="quiet">{t(`message.${message.kind}`)}</p>
  return (
    <>
      {message.quote ? <div className="quoted"><b>{message.quote.name}</b> {message.quote.words || t('message.deleted')}</div> : null}
      {message.text === '' ? null : <div className={`words${message.kind === 'emote' ? ' emote' : ''}`}><Words text={message.text} people={data.people} me={data.name} />{message.edited ? <span className="quiet small"> {t('message.edited')}</span> : null}</div>}
      <Attached message={message} />
      <Reactions message={message} onReact={doings.react} />
    </>
  )
}

type Opened = 'menu' | 'emoji' | null
const KEYS: Record<string, string> = { t: 'thread', f: 'forward', a: 'save', m: 'remind', u: 'unread', p: 'pin', l: 'link', c: 'copy', e: 'edit', Delete: 'delete', Backspace: 'delete' }

export const Message = memo(function Message({ line, around }: { line: Line; around: Around }) {
  const { t, locale } = useLink()
  const { message, head } = line
  const doings = useDoings(message, around)
  const [opened, setOpened] = useState<Opened>(null)
  const isQuiet = message.kind === 'deleted' || message.kind === 'encrypted'
  const time = timeOf(message.at, locale)
  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    if (event.target !== event.currentTarget || event.ctrlKey || event.metaKey || event.altKey || isQuiet) return
    const does = KEYS[event.key]
    if (does === undefined && event.key !== 'r' && event.key !== 'Enter') return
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
    <article className={`message${head ? ' head' : ''}${message.saved ? ' saved' : ''}${message.pinned ? ' pinned' : ''}${message.to_me ? ' to-me' : ''}`} data-id={message.id} tabIndex={-1} aria-label={`${message.name}, ${time}`} onKeyDown={onKeyDown} onContextMenu={onContextMenu}>
      {message.pinned || message.saved ? <div className="marks"><Icon name={message.pinned ? 'pin' : 'save'} /> {t(message.pinned ? 'pin.is' : 'save.is')}</div> : null}
      <div className="gutter">{head ? <Face name={message.name} /> : <time dateTime={message.at}>{time}</time>}</div>
      <div className="content">
        {head ? <header><b>{message.name}</b> <time dateTime={message.at}>{time}</time></header> : null}
        {around.editing === message.id ? <Editing message={message} onClose={() => around.onEdit(null)} /> : <Body message={message} doings={doings} />}
        {message.replies > 0 && !around.inThread ? <button type="button" className="replies" onClick={() => around.onThread(message.id)}><Icon name="thread" /> {t(message.replies === 1 ? 'thread.one' : 'thread.many').replace('{count}', String(message.replies))}</button> : null}
      </div>
      {isQuiet || around.editing === message.id ? null : <Toolbar message={message} doings={doings} opened={opened} setOpened={setOpened} />}
    </article>
  )
})
