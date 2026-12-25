import { useCall, useEditor, useEffect, useRef, useRemember, useState, useT, type Doc, type Json } from '@a-cloud/ui'
import { DOCUMENT_BYTES } from '@a-cloud/ui/protocol'
import type { Act } from './act.ts'
import { told, type Status } from './draft.ts'
import type { EditData, Writing } from './editing.ts'
import { useWrite } from './visits.ts'

const PAUSE = 800
const AGAIN = 3000
const HERE = 45_000
const TRIES = 10
const BETWEEN = 300
const COMES_BACK = 60_000

type Waiting = { title?: string; doc?: Doc | null; files: string[] }
export type Start = { title: string; doc: Doc | null; saved_at: string | null }
export type Reached = { version: number; saved: number }

type LeftTitle = { room: number; title: string; at: number }

type Settled = { reach: number | null; is_whole: boolean; is_long?: boolean }

export const isLong = (doc: Json): boolean => new TextEncoder().encode(JSON.stringify(doc)).length > DOCUMENT_BYTES

const pause = (time: number) => new Promise<void>((done) => setTimeout(done, time))

const isEmpty = (waiting: Waiting): boolean => waiting.title === undefined && waiting.doc === undefined && waiting.files.length === 0

export const later = (one: string | null, other: string | null): string | null => (one !== null && (other === null || Date.parse(one) > Date.parse(other)) ? one : other)

export const joined = (older: Waiting, newer: Waiting): Waiting => ({ ...older, ...newer, files: [...older.files, ...newer.files] })

export const titleLeft = (left: LeftTitle | null, room: number, now: number): string | null => (left !== null && left.room === room && now - left.at < COMES_BACK ? left.title : null)

function useLeftTitle(room: number) {
  const [left, remember] = useRemember<LeftTitle | null>(null, 'title')
  const [back] = useState(() => titleLeft(left, room, Date.now()))
  const isKept = useRef(left !== null)
  const keep = (title: string) => {
    isKept.current = true
    remember({ room, title, at: Date.now() })
  }
  const drop = () => {
    if (isKept.current) remember(null)
    isKept.current = false
  }
  return { back, keep, drop }
}

function useStay(id: number, room: number) {
  const call = useCall()
  useEffect(() => {
    const timer = setInterval(() => void call('post', `/pages/${id}/room/here`, { room }), HERE)
    return () => {
      clearInterval(timer)
      void call('post', `/pages/${id}/room/leave`, { room })
    }
  }, [])
}

function useParts(id: number, room: number, onTitle: () => void) {
  const call = useCall()
  const waiting = useRef<Waiting>({ files: [] })
  const running = useRef<Promise<boolean> | null>(null)
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined)
  const gone = useRef(false)
  const [state, setState] = useState<{ status: Status | null; reason: string }>({ status: null, reason: '' })
  const [savedAt, setSavedAt] = useState<string | null>(null)
  const send = async (): Promise<boolean> => {
    if (isEmpty(waiting.current)) return true
    const { files, ...text } = waiting.current
    waiting.current = { files: [] }
    const { data, errors } = await call('put', `/pages/${id}/room`, { room, ...text } as Record<string, Json>, { files })
    const failure = Object.values(errors)[0] ?? (data === undefined ? 'failed 0' : undefined)
    if (failure === undefined) {
      if (text.title !== undefined && waiting.current.title === undefined) onTitle()
      setState({ status: 'saved', reason: '' })
      setSavedAt((data as { saved_at: string }).saved_at)
      return send()
    }
    waiting.current = joined({ ...text, files }, waiting.current)
    setState({ status: 'failed', reason: told(failure) })
    if (told(failure) === '' && !gone.current) plan(AGAIN)
    return false
  }
  const flush = async (): Promise<boolean> => {
    clearTimeout(timer.current)
    if (running.current) await running.current
    running.current = send()
    return running.current.finally(() => (running.current = null))
  }
  const plan = (wait: number) => {
    clearTimeout(timer.current)
    timer.current = setTimeout(() => void flush(), wait)
  }
  const add = (part: Partial<Waiting>, wait: number) => {
    waiting.current = joined(waiting.current, { files: [], ...part })
    plan(wait)
  }
  useEffect(
    () => () => {
      gone.current = true
      void flush()
    },
    [],
  )
  return { ...state, savedAt, waiting, add, flush, setState }
}

function useText(id: number, room: number, start: Start) {
  const call = useCall()
  const left = useLeftTitle(room)
  const parts = useParts(id, room, left.drop)
  const [title, setTitle] = useState(left.back ?? start.title)
  const [doc, setDoc] = useState(start.doc)
  const [locked, setLocked] = useState(false)
  const editor = useEditor()
  useStay(id, room)
  useEffect(() => {
    if (left.back !== null) parts.add({ title: left.back }, 0)
  }, [])
  useEffect(() => {
    if (parts.waiting.current.title === undefined) setTitle(start.title)
  }, [start.title])
  useEffect(() => setDoc(start.doc), [start.saved_at])
  const change = (changes: { title?: string; doc?: Doc }) => {
    if (changes.title !== undefined) {
      setTitle(changes.title)
      left.keep(changes.title)
      parts.setState({ status: 'unsaved', reason: '' })
    }
    if (changes.doc !== undefined) setDoc(changes.doc)
    parts.add(changes, changes.doc === undefined ? PAUSE : 0)
  }
  const reached = async () => (await call('get', `/pages/${id}/room?room=${room}`)).data as Reached | undefined
  const settle = async (): Promise<Settled> => {
    setLocked(true)
    const { stored, value } = await editor.flush()
    if (!stored && isLong(value)) return { reach: null, is_whole: false, is_long: true }
    if (stored && value !== null) parts.add({ doc: value }, 0)
    const sent = await parts.flush()
    const end = stored && sent ? await reached() : undefined
    if (end === undefined) return { reach: null, is_whole: false }
    let now: Reached | undefined = end
    for (let tries = 0; tries < TRIES && (now?.saved ?? 0) < end.version; tries += 1) {
      await pause(BETWEEN)
      now = await reached()
    }
    return { reach: end.version, is_whole: (now?.saved ?? 0) >= end.version }
  }
  const enter = () => setLocked(false)
  const status: Status = locked ? 'saving' : parts.status ?? (start.saved_at === null ? 'fresh' : 'saved')
  const savedAt = later(parts.savedAt, start.saved_at)
  return { title, doc, status, reason: parts.reason, savedAt, editor, locked, change, add: (file: string) => parts.add({ files: [file] }, 0), settle, enter }
}

export function useTogether({ id, draft }: EditData, room: number, act: Act): Writing {
  const t = useT()
  const visit = useWrite()
  const { settle, ...text } = useText(id, room, draft)
  const busy = useRef(false)
  const whole = async (): Promise<number | string> => {
    const { reach, is_whole, is_long } = await settle()
    if (is_long) return t('edit.long')
    if (reach === null) return t('edit.failed')
    return is_whole ? reach : t('together.behind')
  }
  const send = async (summary: string, notify: boolean): Promise<string | undefined> => {
    const reach = await whole()
    if (typeof reach === 'string') return reach
    const { waiting, ...errors } = await visit('post', `/pages/${id}/room/publish`, { room, reach, title: text.title, summary, quiet: !notify })
    return waiting === undefined ? Object.values(errors)[0] : t('together.behind')
  }
  const publish = async (summary = '', notify = true) => {
    if (busy.current) return
    busy.current = true
    const failure = await send(summary, notify)
    busy.current = false
    if (failure === undefined) return
    act.say(failure)
    text.enter()
  }
  const discard = async () => void (await act.run('delete', `/pages/${id}/room/draft`))
  const save = async () => (await settle()).reach !== null
  const complete = async () => {
    const reach = await whole()
    if (typeof reach === 'string') act.say(reach)
    return typeof reach === 'number'
  }
  return { ...text, conflict: false, newer: false, keepMine: () => undefined, takeOther: () => undefined, save, complete, publish, overwrite: publish, discard }
}
