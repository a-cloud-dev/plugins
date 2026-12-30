import { useEffect, useRef, useState } from 'react'
import { whenOf } from '../../page/shared/clock.ts'
import { draftOf, draftParts, withSubject } from '../../page/shared/feed.ts'
import { withEmoji } from '../../page/shared/emoji.ts'
import { MOST_BYTES } from '../../page/shared/sizes.ts'
import { readReminder } from '../../page/shared/remind.ts'
import { useLink } from './context.ts'
import { useBeginning } from './useBeginning.ts'
import { SOUGHT } from '../sealed/finding.ts'
import { newKey, onlyOnce, PICKED, type PickedFile, type Pending, type Quote } from './link.ts'

const TYPING_MS = 4000
const DRAFT_MS = 400
const UNSAVED_MS = 2000
const MOST_FILES = 10

export type Writing = ReturnType<typeof useWriting>
export type Chosen = { key: string; name: string; id: string | null; held: (() => Promise<string>) | null; failed: boolean; node?: string; copied?: boolean; size?: number }
export type Linked = { nodes: string[]; copies: string[] }

export const linkedIn = (files: readonly Chosen[]): Linked => ({ nodes: files.flatMap((one) => (one.node && !one.copied ? [one.node] : [])), copies: files.flatMap((one) => (one.node && one.copied ? [one.node] : [])) })

function useBeats(thread: string | null, saved: string) {
  const { call, data, begins } = useLink()
  const typed = useRef(0)
  const kept = useRef<string | null>(saved)
  const since = useRef(0)
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined)
  const waiting = useRef<string | null>(null)
  const saving = useRef<Promise<unknown>>(Promise.resolve())
  const at = `/c/${data.room}`
  const keepNow = () => {
    clearTimeout(timer.current)
    const text = waiting.current
    waiting.current = null
    if (text === null || text === kept.current) return
    kept.current = text
    saving.current = saving.current.then(async () => {
      const { ok } = await call(`${at}/draft`, { thread, text })
      if (ok || kept.current !== text) return
      kept.current = null
      waiting.current ??= text
    })
  }
  useEffect(() => {
    const leaving = ['blur', 'pagehide'] as const
    for (const name of leaving) window.addEventListener(name, keepNow)
    return () => {
      for (const name of leaving) window.removeEventListener(name, keepNow)
      keepNow()
    }
  }, [])
  return {
    typing: () => {
      if (begins !== null || Date.now() - typed.current < TYPING_MS) return
      typed.current = Date.now()
      void call(`${at}/typing`, { on: true })
    },
    keep: (text: string) => {
      if (begins !== null) return
      clearTimeout(timer.current)
      if (waiting.current === null) since.current = Date.now()
      waiting.current = text
      timer.current = setTimeout(keepNow, Math.min(DRAFT_MS, Math.max(0, since.current + UNSAVED_MS - Date.now())))
    },
    stop: () => {
      clearTimeout(timer.current)
      waiting.current = null
      kept.current = ''
      typed.current = 0
    },
    saved: () => saving.current,
  }
}

export function useFiles(into: string) {
  const { upload, tell, t, data, begins, sealed: { desk } } = useLink()
  const [files, setFiles] = useState<Chosen[]>([])
  const add = (list: Iterable<File>) => {
    if (begins?.sealed || (data.encrypted && desk === null)) return tell('say', t('sealed.noFiles'))
    const wanted = [...list]
    const free = MOST_FILES - files.length
    if (wanted.length > free) tell('say', t('write.tooMany'))
    for (const file of wanted.slice(0, free)) {
      if (file.size > MOST_BYTES) {
        tell('say', t('write.tooLarge'))
        continue
      }
      const key = newKey()
      const settle = (change: Partial<Chosen>) => setFiles((before) => before.map((one) => (one.key === key ? { ...one, ...change } : one)))
      const held = begins ? onlyOnce(() => upload(file.name, file)) : null
      setFiles((before) => [...before, { key, name: file.name, id: null, held, failed: false }])
      if (held) continue
      const brings = data.encrypted && desk ? desk.files.packs(file, (bytes) => upload('sealed', bytes)) : upload(file.name, file)
      brings.then((id) => settle({ id }), () => settle({ failed: true }))
    }
  }
  useEffect(() => {
    const take = (event: Event) => {
      const { into: at, file } = (event as CustomEvent<PickedFile>).detail
      if (at !== into) return
      setFiles((before) => {
        if (before.length < MOST_FILES) return before.some((one) => one.node === file.id) ? before : [...before, { key: newKey(), name: file.name, id: null, held: null, failed: false, node: file.id, copied: false, size: file.size }]
        tell('say', t('write.tooMany'))
        return before
      })
    }
    addEventListener(PICKED, take)
    return () => removeEventListener(PICKED, take)
  }, [])
  const turn = ({ key, size = 0, copied }: Chosen) => {
    if (!copied && size > MOST_BYTES) return tell('say', t('write.tooLarge'))
    setFiles((before) => before.map((one) => (one.key === key ? { ...one, copied: !copied } : one)))
  }
  return { files, turn, add, drop: (key: string) => setFiles((before) => before.filter((one) => one.key !== key)), clear: () => setFiles([]) }
}

type Asked = { asPost: boolean; thread: string | null; draft: string; quote: Quote | null; onQuote: (quote: Quote | null) => void; onPending: (change: (before: Pending[]) => Pending[]) => void }

function useLocal(clear: () => void) {
  const { call, tell, t, locale, data } = useLink()
  return (said: string): boolean => {
    const [, name = '', rest = ''] = /^\/(remind|search|status|shortcuts)\b\s*([\s\S]*)$/i.exec(said) ?? []
    if (name === '') return false
    if (data.encrypted && name === 'remind') {
      tell('say', t('sealed.noCommand'))
      return true
    }
    if (data.encrypted && name === 'search') {
      dispatchEvent(new CustomEvent(SOUGHT, { detail: rest }))
      clear()
      return true
    }
    if (name === 'remind') {
      const reminder = readReminder(rest)
      if (!reminder) {
        tell('say', t('remind.how'))
        return true
      }
      void call('/reminders', { ...reminder, key: newKey() }).then(({ ok, reason }) => tell('say', ok ? t('remind.set').replace('{when}', whenOf(reminder.at, locale)) : reason))
    } else if (name === 'search') tell('go', `/search?query=${encodeURIComponent(rest)}`)
    else tell('key', name)
    clear()
    return true
  }
}

export function useWriting({ asPost, thread, draft, quote, onQuote, onPending }: Asked) {
  const { data, call, tell, t } = useLink()
  const [start] = useState(() => (asPost ? draftParts(draft) : { subject: '', rest: draft }))
  const [text, setText] = useState(start.rest)
  const [subject, setSubject] = useState(start.subject)
  const [everywhere, setEverywhere] = useState(false)
  const [level, setLevel] = useState('')
  const [also, setAlso] = useState<string[]>([])
  const beats = useBeats(thread, draft)
  const chosen = useFiles(thread ?? '')
  const write = (next: string) => {
    setText(next)
    if (next !== '' && !next.startsWith('/')) beats.typing()
    beats.keep(draftOf(subject, next))
  }
  const about = (next: string) => {
    setSubject(next)
    beats.keep(draftOf(next, text))
  }
  const clear = () => {
    beats.stop()
    setText('')
    setSubject('')
    chosen.clear()
    setEverywhere(false)
    setLevel('')
    setAlso([])
    onQuote(null)
  }
  const local = useLocal(clear)
  const beginning = useBeginning(text === '' && chosen.files.length > 0 ? ' ' : text)

  const spread = async (rooms: string[], events: string[], level: string, key: string) => {
    const missed: string[] = []
    let why = ''
    for (const [at, to] of rooms.entries()) {
      const { ok, reason } = await call(`/c/${data.room}/spread`, { events, to, level, key: `${key}-${at}` })
      if (ok) continue
      missed.push(data.others.find((one) => one.id === to)?.name ?? '')
      why = reason
    }
    if (missed.length > 0) tell('say', t('also.missed').replace('{names}', missed.join(', ')).replace('{reason}', why))
    else if (rooms.length > 0) tell('say', t('also.done').replace('{count}', String(rooms.length + 1)))
  }
  const say = async (pending: Pending, input: object, files: string[], rooms: string[]) => {
    onPending((before) => [...before.filter((one) => one.key !== pending.key), { ...pending, failed: '' }])
    await beats.saved()
    const { ok, value, reason } = await call(`/c/${data.room}/say`, input, files)
    if (!ok) onPending((before) => before.map((one) => (one.key === pending.key ? { ...one, failed: reason } : one)))
    else {
      onPending((before) => before.map((one) => (one.key === pending.key ? { ...one, event: value?.event ?? '' } : one)))
      setTimeout(() => onPending((before) => before.filter((one) => one.key !== pending.key)), 4000)
      await spread(rooms, value?.events ?? [], pending.level, pending.key)
    }
  }
  const command = async (said: string, before: string) => {
    const { ok, value, reason } = await call(`/c/${data.room}/say`, { text: said, thread, quote: null, everywhere: false, key: newKey() })
    if (!ok) {
      setText(before)
      tell('say', reason)
    } else if (value?.note) tell('say', t(value.note))
    if (value?.go) tell('go', value.go)
  }
  const isReady = (text.trim() !== '' || chosen.files.length > 0) && chosen.files.every((one) => one.id !== null || one.held !== null || one.node !== undefined) && beginning?.isReady !== false
  const send = () => {
    const typed = withEmoji(text.trim())
    const said = typed === '' ? typed : withSubject(subject, typed)
    const files = chosen.files.flatMap((one) => (one.id === null ? [] : [one.id]))
    const linked = linkedIn(chosen.files)
    const count = files.length + linked.nodes.length + linked.copies.length
    if (!isReady || (count === 0 && subject === '' && local(said))) return false
    if (beginning) {
      beginning.send({ text: said, files: chosen.files.flatMap((one) => (one.held ? [one.held] : [])), linked, level })
      return false
    }
    clear()
    if (said.startsWith('/') && count === 0) {
      void command(said, text)
      return true
    }
    const key = newKey()
    const input = { text: said, thread, quote: quote?.event ?? null, everywhere, level, key, ...linked }
    const pending: Pending = { key, text: said, files: count, failed: '', thread, quote: quote?.event ?? null, level, event: '', again: () => void say(pending, input, files, also) }
    void say(pending, input, files, also)
    return true
  }
  return { text, write, subject, about, send, isReady, everywhere, setEverywhere, level, setLevel, also, setAlso, chosen }
}
