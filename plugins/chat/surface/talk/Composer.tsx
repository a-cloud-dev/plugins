import { useEffect, useRef, useState, type KeyboardEvent, type RefObject } from 'react'
import { suggestions, type Suggestion } from '../../page/shared/suggest.ts'
import { useLink, useMenu } from './context.ts'
import { AlsoIn } from './AlsoIn.tsx'
import { Icon, Tool } from './icons.tsx'
import type { Pending, Quote } from './link.ts'
import { beforeCaret, newLine, replaceBefore, type Format } from './editor.ts'
import { RichField } from './RichField.tsx'
import { useDropping } from './useDropping.ts'
import { keepFocus } from './ready.ts'
import { useWriting, type Writing } from './useWriting.ts'
import { NARROW, within, WritingBar } from './WritingBar.tsx'

type Props = { thread: string | null; draft: string; quote: Quote | null; onQuote: (quote: Quote | null) => void; onPending: (change: (before: Pending[]) => Pending[]) => void; onEditLast: () => void; placeholder: string; asPost?: boolean }
type Field = RefObject<HTMLDivElement | null>

function Offered({ offered, at, onPick }: { offered: Suggestion[]; at: number; onPick: (one: Suggestion) => void }) {
  if (offered.length === 0) return null
  return (
    <div className="offered" role="listbox" id="offered">
      {offered.map((one, index) => (
        <button key={one.id} type="button" role="option" id={`offered-${index}`} aria-selected={index === at} tabIndex={-1} onMouseDown={keepFocus} onClick={() => onPick(one)}>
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

function Files({ writing }: { writing: Writing }) {
  const { t, tell } = useLink()
  const menu = useMenu()
  const linked = writing.chosen.files.flatMap((one) => (one.node && !one.copied ? [{ id: one.node, name: one.name, size: one.size ?? 0 }] : []))
  if (writing.chosen.files.length === 0) return null
  return (
    <>
    <ul className="files">
      {writing.chosen.files.map((file) => (
        <li key={file.key} className={file.failed ? 'problem' : undefined}>
          <Icon name={file.node && !file.copied ? 'folder' : 'file'} /> <span className="name">{file.name}</span>
          <span className="quiet">{file.failed ? t('write.uploadFailed') : file.node ? (file.copied ? t('write.isCopy') : '') : file.id === null && file.held === null ? t('write.uploading') : ''}</span>
          {file.node ? <Tool icon="more" label={`${t('more')}: ${file.name}`} opens onPress={(event) => void menu(file.name, [{ id: 'turn', label: t(file.copied ? 'write.asLink' : 'write.asCopy'), icon: file.copied ? 'link' : 'copy' }], event.currentTarget, () => writing.chosen.turn(file))} /> : null}
          <Tool icon="close" label={`${t('write.dropFile')} ${file.name}`} onPress={() => writing.chosen.drop(file.key)} />
        </li>
      ))}
    </ul>
    {linked.length > 0 ? <p className="access">{t('write.linked')} <button type="button" className="link" onClick={() => tell('share', linked)}>{t('write.share')}</button></p> : null}
    </>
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
  const { t, data, begins, call, sealed } = useLink()
  const writing = useWriting({ asPost, thread, draft, quote, onQuote, onPending })
  const field = useRef<HTMLDivElement>(null)
  const [on, setOn] = useState<Format[]>([])
  const [isMarked, setMarked] = useState(false)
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
    if (!asPost && begins === null && (quote || thread || matchMedia('(pointer: fine)').matches)) field.current?.focus({ preventScroll: true })
  }, [quote?.event])
  const onSend = () => {
    if (!writing.send()) return
    setOpen(!asPost)
    if (!asPost) setLarge(false)
  }
  useEffect(() => {
    if ((sealed.draft?.goesUntil ?? 0) > Date.now()) void call(`/c/${data.room}/draft`, { thread, text: draft }).then(onSend)
  }, [])
  const onKey = useTyping({ writing, field, large, onSend, onLarge: () => setLarge(!large), onEditLast })
  if (!isOpen && !quote) return <div ref={whole} className="composer"><button type="button" className="start" onClick={() => setOpen(true)}><Icon name="edit" /> {placeholder}</button></div>
  const onKeyDown = (event: KeyboardEvent) => {
    if (!hints.onKey(event)) onKey(event)
  }
  return (
    <div ref={whole} className={`composer${large ? ' large' : ''}${formats || (isMarked && innerWidth < NARROW) || quote || writing.text.length > SHORT || writing.text.includes('\n') ? ' long' : ''}`}>
      <Offered offered={hints.offered} at={hints.at} onPick={hints.pick} />
      <div className="field">
        {asPost ? <div className="subject-line"><input autoFocus value={writing.subject} maxLength={150} placeholder={t('post.subject')} aria-label={t('post.subject')} onChange={(event) => writing.about(event.target.value)} onKeyDown={(event) => { if (event.key === 'Enter') { event.preventDefault(); field.current?.focus() } }} /><Tool icon="close" label={t('post.close')} onPress={() => setOpen(false)} /></div> : null}
        {writing.level === '' ? null : <div className={`level ${writing.level}`}><Icon name="important" /> {t(`level.${writing.level}`)}<Tool icon="close" label={t('level.drop')} onPress={() => writing.setLevel('')} /></div>}
        {quote ? <div className="quoted"><b>{quote.name}</b> <span>{quote.words}</span><Tool icon="close" label={t('quote.drop')} onPress={() => onQuote(null)} /></div> : null}
        {asPost ? <AlsoIn chosen={writing.also} onChange={writing.setAlso} /> : null}
        <Files writing={writing} />
        <div className="line-in">
          <RichField field={field} value={writing.text} label={asPost ? t('post.words') : placeholder} placeholder={asPost ? t('post.words') : placeholder} offered={{ count: hints.offered.length, at: hints.at }} onText={writing.write} onFormats={setOn} onMarked={setMarked} onFiles={writing.chosen.add} onKeyDown={onKeyDown} />
          <WritingBar thread={thread} field={field} writing={writing} asks={thread === null && begins === null} asPost={asPost} on={on} onChange={setOn} formats={formats} isMarked={isMarked} onFormats={() => setFormats(!formats)} large={large} onLarge={() => setLarge(!large)} onSend={onSend} />
        </div>
      </div>
      {thread !== null && data.canBegin ? <label className="everywhere"><input type="checkbox" checked={writing.everywhere} onChange={(event) => writing.setEverywhere(event.target.checked)} /> {t('write.everywhere')}</label> : null}
      {large ? <p className="hint">{t('write.largeHint')}</p> : null}
    </div>
  )
}
