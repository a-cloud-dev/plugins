import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type RefObject } from 'react'
import { suggestions, type Suggestion } from '../../page/shared/suggest.ts'
import { useLink } from './context.ts'
import { Emoji } from './Emoji.tsx'
import { Icon, Tool, type IconName } from './icons.tsx'
import type { Pending, Quote } from './link.ts'
import { continued, prefixed, wrapped } from './markup.ts'
import { useWriting } from './useWriting.ts'

type Props = { thread: string | null; draft: string; quote: Quote | null; onQuote: (quote: Quote | null) => void; onPending: (change: (before: Pending[]) => Pending[]) => void; onEditLast: () => void; placeholder: string }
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

function Bar({ writing, insert, formats, onFormats, isThread }: { writing: Writing; insert: (what: string) => void; formats: boolean; onFormats: () => void; isThread: boolean }) {
  const { t } = useLink()
  const input = useRef<HTMLInputElement>(null)
  const bar = useRef<HTMLDivElement>(null)
  const [picking, setPicking] = useState(false)
  return (
    <div ref={bar} className="bar">
      <input ref={input} type="file" multiple hidden onChange={(event) => { writing.chosen.add(event.target.files ?? []); event.target.value = '' }} />
      <Tool icon="attach" label={t('write.attach')} onPress={() => input.current?.click()} />
      <Tool icon="format" label={t('write.formats')} pressed={formats} onPress={onFormats} />
      <Tool icon="smile" label={t('write.emoji')} expanded={picking} onPress={() => setPicking(!picking)} />
      <Tool icon="mention" label={t('write.mention')} onPress={() => insert('@')} />
      {isThread ? <label className="everywhere"><input type="checkbox" checked={writing.everywhere} onChange={(event) => writing.setEverywhere(event.target.checked)} /> {t('write.everywhere')}</label> : null}
      <button type="button" className="send" aria-label={t('write.send')} title={t('write.send')} disabled={!writing.isReady} onMouseDown={(event) => event.preventDefault()} onClick={writing.send}><Icon name="send" /></button>
      {picking ? <Emoji anchor={bar} onChoose={(sign) => insert(`${sign} `)} onClose={() => setPicking(false)} /> : null}
    </div>
  )
}

const MARKS: Record<string, string> = { b: '*', i: '_', e: '`' }

export function Composer({ thread, draft, quote, onQuote, onPending, onEditLast, placeholder }: Props) {
  const { t } = useLink()
  const writing = useWriting({ thread, draft, quote, onQuote, onPending })
  const { field, change, insert } = useField(writing)
  const hints = useOffered(writing, field, change)
  const [formats, setFormats] = useState(false)
  useEffect(() => {
    if (quote || thread || matchMedia('(pointer: fine)').matches) field.current?.focus({ preventScroll: true })
  }, [quote?.event])
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.nativeEvent.isComposing || hints.onKey(event)) return
    const mark = MARKS[event.key.toLowerCase()]
    if ((event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && mark !== undefined) {
      event.preventDefault()
      change((text, from, to) => wrapped(text, from, to, mark))
    } else if (event.key === 'Enter' && event.shiftKey) {
      const more = continued(writing.text, field.current?.selectionStart ?? 0)
      if (more === null) return
      event.preventDefault()
      if (more !== '') insert(`\n${more}`)
      else change((text, from) => ({ text: `${text.slice(0, text.lastIndexOf('\n', from - 1) + 1)}${text.slice(from)}`, from: text.lastIndexOf('\n', from - 1) + 1, to: text.lastIndexOf('\n', from - 1) + 1 }))
    } else if (event.key === 'Enter') {
      event.preventDefault()
      writing.send()
    } else if (event.key === 'ArrowUp' && writing.text === '' && !event.altKey) {
      event.preventDefault()
      onEditLast()
    }
  }
  return (
    <div className="composer">
      <Offered offered={hints.offered} at={hints.at} onPick={hints.pick} />
      <div className="field">
        {formats ? <Formats change={change} /> : null}
        {quote ? <div className="quoted"><b>{quote.name}</b> <span>{quote.words}</span><Tool icon="close" label={t('quote.drop')} onPress={() => onQuote(null)} /></div> : null}
        <textarea
          ref={field}
          rows={1}
          value={writing.text}
          maxLength={20_000}
          placeholder={placeholder}
          aria-label={placeholder}
          aria-expanded={hints.offered.length > 0}
          aria-controls="offered"
          aria-activedescendant={hints.offered.length > 0 ? `offered-${hints.at}` : undefined}
          role="combobox"
          onChange={(event) => writing.write(event.target.value)}
          onKeyDown={onKeyDown}
          onPaste={(event) => {
            if (event.clipboardData.files.length === 0) return
            event.preventDefault()
            writing.chosen.add(event.clipboardData.files)
          }}
          onDrop={(event) => {
            if (event.dataTransfer.files.length === 0) return
            event.preventDefault()
            writing.chosen.add(event.dataTransfer.files)
          }}
        />
        <Files writing={writing} />
        <Bar writing={writing} insert={insert} formats={formats} onFormats={() => setFormats(!formats)} isThread={thread !== null} />
      </div>
    </div>
  )
}
