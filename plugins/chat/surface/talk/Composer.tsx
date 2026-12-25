import { useEffect, useRef, useState, type KeyboardEvent, type RefObject } from 'react'
import { suggestions, type Suggestion } from '../../page/shared/suggest.ts'
import { useLink } from './context.ts'
import { AlsoIn } from './AlsoIn.tsx'
import { Emoji } from './Emoji.tsx'
import { Icon, Tool, type IconName } from './icons.tsx'
import type { Pending, Quote } from './link.ts'
import { beforeCaret, format, formatsHere, newLine, replaceBefore, type as typeIn, type Format } from './editor.ts'
import { Choices } from './Popup.tsx'
import { RichField } from './RichField.tsx'
import { useDropping } from './useDropping.ts'
import { writeIn } from './ready.ts'
import { useWriting } from './useWriting.ts'

type Props = { thread: string | null; draft: string; quote: Quote | null; onQuote: (quote: Quote | null) => void; onPending: (change: (before: Pending[]) => Pending[]) => void; onEditLast: () => void; placeholder: string; asPost?: boolean }
type Writing = ReturnType<typeof useWriting>

const STYLES: [Format, IconName][] = [['bold', 'bold'], ['italic', 'italic'], ['strike', 'strike'], ['code', 'code']]
const ROWS: [Format, IconName][] = [['bullet', 'bullet'], ['number', 'number'], ['quote', 'quote']]
type Field = RefObject<HTMLDivElement | null>

const within = (field: Field, does: (node: HTMLElement) => void) => {
  const node = field.current
  if (!node) return
  if (document.activeElement !== node) writeIn(node)
  does(node)
}

function Offered({ offered, at, onPick }: { offered: Suggestion[]; at: number; onPick: (one: Suggestion) => void }) {
  if (offered.length === 0) return null
  return (
    <div className="offered" role="listbox" id="offered">
      {offered.map((one, index) => (
        <button key={one.id} type="button" role="option" id={`offered-${index}`} aria-selected={index === at} tabIndex={-1} onMouseDown={(event) => event.preventDefault()} onClick={() => onPick(one)}>
          <b>{one.label}</b> <span className="quiet">{one.hint}</span>
        </button>
      ))}
    </div>
  )
}

function useOffered(writing: Writing, field: Field) {
  const { data, t } = useLink()
  const [at, setAt] = useState(0)
  const [closed, setClosed] = useState<string | null>(null)
  const before = field.current ? beforeCaret(field.current) : ''
  const found = before === '' || closed === writing.text ? [] : suggestions(before, { people: [...data.people.filter((name) => name !== data.name), ...data.tags.map((tag) => tag.name)], channels: data.channels, hint: (name) => t(`command.${name}`) })
  const offered = found.some((one) => one.next.trimEnd() === before) ? [] : found
  useEffect(() => setAt(0), [writing.text])
  const pick = (one: Suggestion) => within(field, (node) => replaceBefore(beforeCaret(node), one.next))
  const onKey = (event: KeyboardEvent): boolean => {
    const step = event.key === 'ArrowDown' ? 1 : event.key === 'ArrowUp' ? -1 : 0
    const chosen = offered[at]
    if (!chosen) return false
    if (step !== 0) setAt((at + step + offered.length) % offered.length)
    else if (event.key === 'Enter' || event.key === 'Tab') pick(chosen)
    else if (event.key === 'Escape') setClosed(writing.text)
    else return false
    event.preventDefault()
    event.stopPropagation()
    return true
  }
  return { offered, at, pick, onKey }
}

const SHORT = 14

const LEVELS = ['', 'important', 'urgent']

function Weight({ writing, asPost }: { writing: Writing; asPost: boolean }) {
  const { t } = useLink()
  const [isOpen, setOpen] = useState(false)
  const place = useRef<HTMLSpanElement>(null)
  const items = (asPost ? [...LEVELS, 'announcement'] : LEVELS).map((id) => ({ id, label: t(id === '' ? 'level.normal' : `level.${id}`), checked: writing.level === id }))
  return (
    <span ref={place}>
      <Tool icon="important" label={t('level.set')} pressed={writing.level !== ''} expanded={isOpen} onPress={() => setOpen(!isOpen)} />
      {isOpen ? <Choices anchor={place} label={t('level.set')} items={items} onChoose={writing.setLevel} onClose={() => setOpen(false)} /> : null}
    </span>
  )
}

const PollTool = () => {
  const { t, tell } = useLink()
  return <Tool icon="poll" label={t('poll.new')} onPress={() => tell('key', 'poll')} />
}

function Formats({ field, on, onChange, writing, asks, asPost }: { asks: boolean; asPost: boolean; field: Field; on: Format[]; onChange: (on: Format[]) => void; writing: Writing }) {
  const { t } = useLink()
  const tool = ([name, icon]: [Format, IconName]) => <Tool key={name} icon={icon} label={t(`write.${name}`)} pressed={on.includes(name)} onPress={() => within(field, () => { format(name); onChange(formatsHere()) })} />
  return (
    <div className="formats" role="toolbar" aria-label={t('write.formats')} onMouseDown={(event) => event.preventDefault()}>
      {STYLES.map(tool)}
      <i />
      {ROWS.map(tool)}
      <i />
      <Weight writing={writing} asPost={asPost} />
      {asks ? <PollTool /> : null}
    </div>
  )
}

function Files({ writing }: { writing: Writing }) {
  const { t } = useLink()
  if (writing.chosen.files.length === 0) return null
  return (
    <ul className="files">
      {writing.chosen.files.map((file) => (
        <li key={file.key} className={file.failed ? 'problem' : undefined}>
          <Icon name="file" /> <span className="name">{file.name}</span>
          <span className="quiet">{file.failed ? t('write.uploadFailed') : file.id === null ? t('write.uploading') : ''}</span>
          <Tool icon="close" label={`${t('write.dropFile')} ${file.name}`} onPress={() => writing.chosen.drop(file.key)} />
        </li>
      ))}
    </ul>
  )
}

function Bar({ asks, writing, insert, formats, onFormats, large, onLarge, onSend }: { asks: boolean; writing: Writing; insert: (what: string) => void; formats: boolean; onFormats: () => void; large: boolean; onLarge: () => void; onSend: () => void }) {
  const { t } = useLink()
  const input = useRef<HTMLInputElement>(null)
  const bar = useRef<HTMLDivElement>(null)
  const [picking, setPicking] = useState(false)
  return (
    <div ref={bar} className="bar">
      <span className="attach"><input ref={input} type="file" multiple hidden onChange={(event) => { writing.chosen.add(event.target.files ?? []); event.target.value = '' }} /></span>
      <Tool icon="format" label={t('write.formats')} pressed={formats} onPress={onFormats} />
      {formats ? <Tool icon="large" label={t('write.large')} pressed={large} onPress={onLarge} /> : null}
      <Tool icon="attach" label={t('write.attach')} onPress={() => input.current?.click()} />
      {asks ? <PollTool /> : null}
      <Tool icon="smile" label={t('write.emoji')} expanded={picking} onPress={() => setPicking(!picking)} />
      <button type="button" className="send" aria-label={t('write.send')} title={t('write.send')} disabled={!writing.isReady} onMouseDown={(event) => event.preventDefault()} onClick={onSend}><Icon name="send" /></button>
      {picking ? <Emoji anchor={bar} onChoose={(sign) => insert(`${sign} `)} onClose={() => setPicking(false)} /> : null}
    </div>
  )
}

type Typing = { writing: Writing; field: Field; large: boolean; onSend: () => void; onLarge: () => void; onEditLast: () => void }

function useTyping({ writing, field, large, onSend, onLarge, onEditLast }: Typing) {
  return (event: KeyboardEvent) => {
    const hasMod = event.ctrlKey || event.metaKey
    if (hasMod && event.shiftKey && event.key.toLowerCase() === 'x') {
      event.preventDefault()
      onLarge()
    } else if (event.key === 'Enter') {
      event.preventDefault()
      if (!hasMod && (large || event.shiftKey)) within(field, newLine)
      else onSend()
    } else if (event.key === 'ArrowUp' && writing.text === '' && !event.altKey) {
      event.preventDefault()
      onEditLast()
    }
  }
}

export function Composer({ thread, draft, quote, onQuote, onPending, onEditLast, placeholder, asPost = false }: Props) {
  const { t, barred, data } = useLink()
  const writing = useWriting({ asPost, thread, draft, quote, onQuote, onPending })
  const field = useRef<HTMLDivElement>(null)
  const [on, setOn] = useState<Format[]>([])
  const hints = useOffered(writing, field)
  const [isOpen, setOpen] = useState(!asPost || draft !== '')
  const whole = useRef<HTMLDivElement>(null)
  useDropping(whole, t('write.drop'), (files) => {
    setOpen(true)
    writing.chosen.add(files)
  })
  const [formats, setFormats] = useState(false)
  const [large, setLarge] = useState(asPost)
  useEffect(() => {
    if (!asPost && (quote || thread || matchMedia('(pointer: fine)').matches)) field.current?.focus({ preventScroll: true })
  }, [quote?.event])
  const onSend = () => {
    if (!writing.send()) return
    setOpen(!asPost)
    if (!asPost) setLarge(false)
  }
  const onKey = useTyping({ writing, field, large, onSend, onLarge: () => setLarge(!large), onEditLast })
  if (!isOpen && !quote) return <div ref={whole} className="composer"><button type="button" className="start" onClick={() => setOpen(true)}><Icon name="edit" /> {placeholder}</button></div>
  const onKeyDown = (event: KeyboardEvent) => {
    if (!hints.onKey(event)) onKey(event)
  }
  return (
    <div ref={whole} className={`composer${large ? ' large' : ''}${formats || quote || writing.text.length > SHORT || writing.text.includes('\n') ? ' long' : ''}`}>
      <Offered offered={hints.offered} at={hints.at} onPick={hints.pick} />
      <div className="field">
        {asPost ? <div className="subject-line"><input autoFocus value={writing.subject} maxLength={150} placeholder={t('post.subject')} aria-label={t('post.subject')} onChange={(event) => writing.about(event.target.value)} onKeyDown={(event) => { if (event.key === 'Enter') { event.preventDefault(); field.current?.focus() } }} /><Tool icon="close" label={t('post.close')} onPress={() => setOpen(false)} /></div> : null}
        {formats || large ? <Formats asPost={asPost} asks={barred && thread === null} field={field} on={on} onChange={setOn} writing={writing} /> : null}
        {writing.level === '' ? null : <div className={`level ${writing.level}`}><Icon name="important" /> {t(`level.${writing.level}`)}<Tool icon="close" label={t('level.drop')} onPress={() => writing.setLevel('')} /></div>}
        {quote ? <div className="quoted"><b>{quote.name}</b> <span>{quote.words}</span><Tool icon="close" label={t('quote.drop')} onPress={() => onQuote(null)} /></div> : null}
        {asPost ? <AlsoIn chosen={writing.also} onChange={writing.setAlso} /> : null}
        <Files writing={writing} />
        <div className="line-in">
          <RichField field={field} value={writing.text} label={asPost ? t('post.words') : placeholder} placeholder={asPost ? t('post.words') : placeholder} offered={{ count: hints.offered.length, at: hints.at }} onText={writing.write} onFormats={setOn} onFiles={writing.chosen.add} onKeyDown={onKeyDown} />
          <Bar asks={!barred && thread === null} writing={writing} insert={(what) => within(field, () => typeIn(what))} formats={formats || large} onFormats={() => setFormats(!formats)} large={large} onLarge={() => setLarge(!large)} onSend={onSend} />
        </div>
      </div>
      {thread !== null && data.canBegin ? <label className="everywhere"><input type="checkbox" checked={writing.everywhere} onChange={(event) => writing.setEverywhere(event.target.checked)} /> {t('write.everywhere')}</label> : null}
      {large ? <p className="hint">{t('write.largeHint')}</p> : null}
    </div>
  )
}
