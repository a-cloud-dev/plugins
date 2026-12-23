import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type RefObject } from 'react'
import { suggestions, type Suggestion } from '../../page/shared/suggest.ts'
import { useLink } from './context.ts'
import { Emoji } from './Emoji.tsx'
import { Icon, Tool, type IconName } from './icons.tsx'
import type { Pending, Quote } from './link.ts'
import { continued, prefixed, wrapped } from './markup.ts'
import { useWriting } from './useWriting.ts'

type Props = { thread: string | null; draft: string; quote: Quote | null; onQuote: (quote: Quote | null) => void; onPending: (change: (before: Pending[]) => Pending[]) => void; onEditLast: () => void; placeholder: string; asPost?: boolean }
type Writing = ReturnType<typeof useWriting>
type Change = { text: string; from: number; to: number }

const SIGNS: [IconName, string, string][] = [['bold', 'write.bold', '*'], ['italic', 'write.italic', '_'], ['strike', 'write.strike', '~'], ['code', 'write.code', '`']]
const ROWS: ['bullet' | 'number' | 'quote', string][] = [['bullet', 'write.bullet'], ['number', 'write.number'], ['quote', 'write.quote']]

function useField(writing: Writing) {
  const field = useRef<HTMLTextAreaElement>(null)
  const wanted = useRef<[number, number] | null>(null)
  useLayoutEffect(() => {
    const area = field.current
    if (!area) return
    area.style.height = 'auto'
    area.style.height = `${Math.min(area.scrollHeight, Math.round(innerHeight * 0.4))}px`
    if (!wanted.current) return
    area.focus()
    area.setSelectionRange(...wanted.current)
    wanted.current = null
  }, [writing.text])
  const change = (how: (text: string, from: number, to: number) => Change) => {
    const area = field.current
    if (!area) return
    const next = how(writing.text, area.selectionStart, area.selectionEnd)
    wanted.current = [next.from, next.to]
    writing.write(next.text)
    if (next.text === writing.text) area.focus()
  }
  const insert = (what: string) => change((text, from, to) => ({ text: text.slice(0, from) + what + text.slice(to), from: from + what.length, to: from + what.length }))
  return { field, change, insert }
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

function useOffered(writing: Writing, field: RefObject<HTMLTextAreaElement | null>, change: ReturnType<typeof useField>['change']) {
  const { data, t } = useLink()
  const [at, setAt] = useState(0)
  const [closed, setClosed] = useState<string | null>(null)
  const end = field.current?.selectionStart ?? writing.text.length
  const before = writing.text.slice(0, Math.min(end, writing.text.length))
  const found = closed === writing.text ? [] : suggestions(before, { people: data.people.filter((name) => name !== data.name), channels: data.channels, hint: (name) => t(`command.${name}`) })
  const offered = found.some((one) => one.next.trimEnd() === before) ? [] : found
  useEffect(() => setAt(0), [writing.text])
  const pick = (one: Suggestion) => change((text) => ({ text: one.next + text.slice(before.length), from: one.next.length, to: one.next.length }))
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

function Formats({ change }: { change: ReturnType<typeof useField>['change'] }) {
  const { t } = useLink()
  return (
    <div className="formats" role="toolbar" aria-label={t('write.formats')}>
      {SIGNS.map(([icon, label, sign]) => <Tool key={icon} icon={icon} label={t(label)} onPress={() => change((text, from, to) => wrapped(text, from, to, sign))} />)}
      <i />
      {ROWS.map(([kind, label]) => <Tool key={kind} icon={kind} label={t(label)} onPress={() => change((text, from, to) => prefixed(text, from, to, kind))} />)}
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

function Bar({ writing, insert, formats, onFormats, large, onLarge, onSend }: { writing: Writing; insert: (what: string) => void; formats: boolean; onFormats: () => void; large: boolean; onLarge: () => void; onSend: () => void }) {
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
      <Tool icon="smile" label={t('write.emoji')} expanded={picking} onPress={() => setPicking(!picking)} />
      <button type="button" className="send" aria-label={t('write.send')} title={t('write.send')} disabled={!writing.isReady} onMouseDown={(event) => event.preventDefault()} onClick={onSend}><Icon name="send" /></button>
      {picking ? <Emoji anchor={bar} onChoose={(sign) => insert(`${sign} `)} onClose={() => setPicking(false)} /> : null}
    </div>
  )
}

const MARKS: Record<string, string> = { b: '*', i: '_', e: '`' }

type Typing = { writing: Writing; large: boolean; onSend: () => void; onLarge: () => void; onEditLast: () => void }

function useTyping({ writing, large, onSend, onLarge, onEditLast }: Typing, { field, change, insert }: ReturnType<typeof useField>) {
  const newLine = (event: KeyboardEvent) => {
    const more = continued(writing.text, field.current?.selectionStart ?? 0)
    if (more === null) return
    event.preventDefault()
    if (more !== '') return insert(`\n${more}`)
    change((text, from) => {
      const start = text.lastIndexOf('\n', from - 1) + 1
      return { text: text.slice(0, start) + text.slice(from), from: start, to: start }
    })
  }
  return (event: KeyboardEvent) => {
    const hasMod = event.ctrlKey || event.metaKey
    const mark = MARKS[event.key.toLowerCase()]
    if (hasMod && !event.altKey && !event.shiftKey && mark !== undefined) {
      event.preventDefault()
      change((text, from, to) => wrapped(text, from, to, mark))
    } else if (hasMod && event.shiftKey && event.key.toLowerCase() === 'x') {
      event.preventDefault()
      onLarge()
    } else if (event.key === 'Enter' && !hasMod && (large || event.shiftKey)) newLine(event)
    else if (event.key === 'Enter') {
      event.preventDefault()
      onSend()
    } else if (event.key === 'ArrowUp' && writing.text === '' && !event.altKey) {
      event.preventDefault()
      onEditLast()
    }
  }
}

function Field({ writing, field, hints, placeholder, onKeyDown }: { writing: Writing; field: RefObject<HTMLTextAreaElement | null>; hints: ReturnType<typeof useOffered>; placeholder: string; onKeyDown: (event: KeyboardEvent) => void }) {
  const take = (files: FileList, event: { preventDefault: () => void }) => {
    if (files.length === 0) return
    event.preventDefault()
    writing.chosen.add(files)
  }
  return (
    <textarea
      ref={field}
      rows={1}
      value={writing.text}
      maxLength={19_800}
      placeholder={placeholder}
      aria-label={placeholder}
      aria-expanded={hints.offered.length > 0}
      aria-controls="offered"
      aria-activedescendant={hints.offered.length > 0 ? `offered-${hints.at}` : undefined}
      role="combobox"
      onChange={(event) => writing.write(event.target.value)}
      onKeyDown={onKeyDown}
      onPaste={(event) => take(event.clipboardData.files, event)}
      onDrop={(event) => take(event.dataTransfer.files, event)}
    />
  )
}

export function Composer({ thread, draft, quote, onQuote, onPending, onEditLast, placeholder, asPost = false }: Props) {
  const { t } = useLink()
  const writing = useWriting({ thread, draft, quote, onQuote, onPending })
  const typed = useField(writing)
  const hints = useOffered(writing, typed.field, typed.change)
  const [formats, setFormats] = useState(false)
  const [large, setLarge] = useState(asPost)
  const [isOpen, setOpen] = useState(!asPost || draft !== '')
  const [subject, setSubject] = useState('')
  useEffect(() => {
    if (!asPost && (quote || thread || matchMedia('(pointer: fine)').matches)) typed.field.current?.focus({ preventScroll: true })
  }, [quote?.event])
  const onSend = () => {
    if (!writing.send(subject)) return
    setSubject('')
    setOpen(!asPost)
    if (!asPost) setLarge(false)
  }
  const onKey = useTyping({ writing, large, onSend, onLarge: () => setLarge(!large), onEditLast }, typed)
  if (!isOpen && !quote) return <div className="composer"><button type="button" className="start" onClick={() => setOpen(true)}><Icon name="edit" /> {placeholder}</button></div>
  const onKeyDown = (event: KeyboardEvent) => {
    if (!event.nativeEvent.isComposing && !hints.onKey(event)) onKey(event)
  }
  return (
    <div className={`composer${large ? ' large' : ''}`}>
      <Offered offered={hints.offered} at={hints.at} onPick={hints.pick} />
      <div className="field">
        {asPost ? <div className="subject-line"><input autoFocus value={subject} maxLength={150} placeholder={t('post.subject')} aria-label={t('post.subject')} onChange={(event) => setSubject(event.target.value)} onKeyDown={(event) => { if (event.key === 'Enter') { event.preventDefault(); typed.field.current?.focus() } }} /><Tool icon="close" label={t('post.close')} onPress={() => setOpen(false)} /></div> : null}
        {formats || large ? <Formats change={typed.change} /> : null}
        {quote ? <div className="quoted"><b>{quote.name}</b> <span>{quote.words}</span><Tool icon="close" label={t('quote.drop')} onPress={() => onQuote(null)} /></div> : null}
        <Files writing={writing} />
        <div className="line-in">
          <Field writing={writing} field={typed.field} hints={hints} placeholder={asPost ? t('post.words') : placeholder} onKeyDown={onKeyDown} />
          <Bar writing={writing} insert={typed.insert} formats={formats || large} onFormats={() => setFormats(!formats)} large={large} onLarge={() => setLarge(!large)} onSend={onSend} />
        </div>
      </div>
      {thread !== null ? <label className="everywhere"><input type="checkbox" checked={writing.everywhere} onChange={(event) => writing.setEverywhere(event.target.checked)} /> {t('write.everywhere')}</label> : null}
      {large ? <p className="hint">{t('write.largeHint')}</p> : null}
    </div>
  )
}
