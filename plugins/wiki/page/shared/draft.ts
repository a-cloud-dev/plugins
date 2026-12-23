import { useCall, useEffect, useRef, useState, type Doc } from '@a-cloud/ui'

const PAUSE = 1200
const AGAIN = 5000
const LOST = /^failed \d+$/
type Text = { title: string; doc: Doc | null }
type Status = 'saved' | 'saving' | 'unsaved' | 'failed' | 'fresh'
type State = { status: Status; savedAt: string | null; reason: string }

const EMPTY: Doc = { type: 'doc', content: [{ type: 'paragraph' }] }

export const told = (failure: string): string => (LOST.test(failure) ? '' : failure)

function useTimer() {
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined)
  const stop = () => clearTimeout(timer.current)
  const start = (then: () => void, wait: number) => {
    stop()
    timer.current = setTimeout(then, wait)
  }
  return { start, stop }
}

function useSender(id: number, base: number, start: Text) {
  const call = useCall()
  const latest = useRef(start)
  const saved = useRef(start)
  const files = useRef<string[]>([])
  const send = async () => {
    const sent = latest.current
    const sending = files.current
    const { data, errors } = await call('put', `/pages/${id}/draft`, { title: sent.title, doc: sent.doc ?? EMPTY, base }, { files: sending })
    const failure = Object.values(errors)[0] ?? (data === undefined ? '' : undefined)
    if (failure !== undefined) return { failure: told(failure) }
    saved.current = sent
    files.current = files.current.filter((file) => !sending.includes(file))
    return { savedAt: (data as { saved_at: string }).saved_at }
  }
  const add = (file: string) => void (files.current = [...files.current, file])
  return { latest, files, add, send, isSaved: () => latest.current === saved.current }
}

export function useDraft(id: number, start: Text & { base: number; saved_at: string | null }) {
  const { latest, files, add, send, isSaved } = useSender(id, start.base, { title: start.title, doc: start.doc })
  const [text, setText] = useState<Text>(latest.current)
  const [state, setState] = useState<State>({ status: start.saved_at === null ? 'fresh' : 'saved', savedAt: start.saved_at, reason: '' })
  const stopped = useRef(false)
  const gone = useRef(false)
  const running = useRef<Promise<boolean> | null>(null)
  const timer = useTimer()
  const save = async (): Promise<boolean> => {
    if (stopped.current || isSaved()) return true
    setState((now) => ({ ...now, status: 'saving' }))
    const { failure, savedAt } = await send()
    if (failure !== undefined) {
      setState((now) => ({ ...now, status: 'failed', reason: failure }))
      if (failure === '' && !gone.current) timer.start(() => void flush(), AGAIN)
      return false
    }
    setState({ status: isSaved() ? 'saved' : 'unsaved', savedAt, reason: '' })
    return save()
  }
  const flush = async (): Promise<boolean> => {
    timer.stop()
    if (running.current) await running.current
    running.current = save()
    return running.current.finally(() => (running.current = null))
  }
  const change = (changes: Partial<Text>) => {
    latest.current = { ...latest.current, ...changes }
    setText(latest.current)
    setState((now) => ({ ...now, status: 'unsaved' }))
    timer.start(() => void flush(), PAUSE)
  }
  const leave = () => {
    gone.current = true
    void flush()
  }
  useEffect(() => leave, [])
  const stop = () => {
    stopped.current = true
    timer.stop()
    return files.current
  }
  const resume = () => {
    if (gone.current) return
    stopped.current = false
    if (!isSaved()) void flush()
  }
  return { ...text, doc: text.doc ?? EMPTY, ...state, change, flush, add, stop, resume }
}
