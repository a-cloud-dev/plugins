import { useCall, useEffect, useRef, useState, type Doc } from '@a-cloud/ui'
import { useUnsent } from './unsent.ts'
import { isLost } from './visits.ts'

const PAUSE = 1200
const AGAIN = 5000
const LONGEST = 8000
type Text = { title: string; doc: Doc | null }
export type Status = 'saved' | 'saving' | 'unsaved' | 'failed' | 'fresh'
type State = { status: Status; reason: string }
type Failure = { reason: string; isNewer: boolean }

const EMPTY: Doc = { type: 'doc', content: [{ type: 'paragraph' }] }

export const pauseFor = (waited: number): number => Math.max(0, Math.min(PAUSE, LONGEST - waited))

export const told = (failure: string): string => (isLost(failure) ? '' : failure)

function useTimer() {
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined)
  const stop = () => clearTimeout(timer.current)
  const start = (then: () => void, wait: number) => {
    stop()
    timer.current = setTimeout(then, wait)
  }
  return { start, stop }
}

function useSender(id: number, me: string, start: Text & { base: number; saved_at: string | null }) {
  const call = useCall()
  const unsent = useUnsent({ page: id, me, since: start.saved_at })
  const saved = useRef<Text>({ title: start.title, doc: start.doc })
  const latest = useRef<Text>(unsent.found ? { title: unsent.found.title, doc: unsent.found.doc } : saved.current)
  const files = useRef<string[]>(unsent.found?.files ?? [])
  const since = useRef(start.saved_at)
  const isSaved = () => latest.current === saved.current
  const keep = (now?: boolean) => unsent.keep({ ...latest.current, files: files.current }, now)
  const send = async (force: boolean): Promise<Failure | undefined> => {
    const sent = latest.current
    const sending = files.current
    keep(true)
    const { data, errors } = await call('put', `/pages/${id}/draft`, { title: sent.title, doc: sent.doc ?? EMPTY, base: start.base, since: since.current, force }, { files: sending })
    const failure = Object.values(errors)[0] ?? (data === undefined ? '' : undefined)
    if (failure !== undefined) return { reason: told(failure), isNewer: errors['newer'] !== undefined }
    saved.current = sent
    files.current = files.current.filter((file) => !sending.includes(file))
    since.current = (data as { saved_at: string }).saved_at
    unsent.saved(since.current)
    if (isSaved()) unsent.drop()
    else keep(true)
  }
  const add = (file: string) => void (files.current = [...files.current, file])
  return { latest, files, lastSaved: () => since.current, add, send, isSaved, keep, drop: unsent.drop, close: unsent.close }
}

export function useDraft(id: number, me: string, start: Text & { base: number; saved_at: string | null }) {
  const { latest, files, lastSaved, add, send, isSaved, keep, drop, close } = useSender(id, me, start)
  const [text, setText] = useState<Text>(latest.current)
  const [state, setState] = useState<State>({ status: start.saved_at === null ? 'fresh' : 'saved', reason: '' })
  const [savedAt, setSavedAt] = useState(start.saved_at)
  const [newer, setNewer] = useState(false)
  const stopped = useRef(false)
  const gone = useRef(false)
  const since = useRef(0)
  const running = useRef<Promise<boolean> | null>(null)
  const timer = useTimer()
  const save = async (force = false): Promise<boolean> => {
    if (stopped.current || isSaved()) return true
    since.current = Date.now()
    setState((now) => ({ ...now, status: 'saving' }))
    const failure = await send(force)
    setNewer(failure?.isNewer ?? false)
    if (failure !== undefined) {
      setState((now) => ({ ...now, status: 'failed', reason: failure.reason }))
      if (failure.reason === '' && !gone.current) timer.start(() => void flush(), AGAIN)
      return false
    }
    setSavedAt(lastSaved())
    setState({ status: isSaved() ? 'saved' : 'unsaved', reason: '' })
    return save()
  }
  const flush = async (force = false): Promise<boolean> => {
    timer.stop()
    if (running.current) await running.current
    running.current = save(force)
    return running.current.finally(() => (running.current = null))
  }
  const change = (changes: Partial<Text>) => {
    if (isSaved()) since.current = Date.now()
    latest.current = { ...latest.current, ...changes }
    keep()
    setText(latest.current)
    setState((now) => ({ ...now, status: 'unsaved' }))
    timer.start(() => void flush(), pauseFor(Date.now() - since.current))
  }
  const leave = () => {
    gone.current = true
    close()
    void flush()
  }
  useEffect(() => {
    if (!isSaved()) void flush()
    return leave
  }, [])
  const stop = () => {
    stopped.current = true
    timer.stop()
    drop()
    return files.current
  }
  const resume = () => {
    if (gone.current) return
    stopped.current = false
    if (!isSaved()) void flush()
  }
  return { ...text, doc: text.doc ?? EMPTY, ...state, savedAt, newer, change, flush, add, stop, resume }
}
