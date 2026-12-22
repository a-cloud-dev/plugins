import { useCall, useEffect, useRef, useState, type Doc } from '@a-cloud/ui'

const PAUSE = 1200
const AGAIN = 5000
const LOST = /^failed \d+$/

export const told = (failure: string): string => (LOST.test(failure) ? '' : failure)
type Text = { title: string; doc: Doc | null }
type Status = 'saved' | 'saving' | 'unsaved' | 'failed' | 'fresh'

const EMPTY: Doc = { type: 'doc', content: [{ type: 'paragraph' }] }

export function useDraft(id: number, start: Text & { saved_at: string | null }) {
  const call = useCall()
  const [text, setText] = useState<Text>({ title: start.title, doc: start.doc })
  const [status, setStatus] = useState<Status>(start.saved_at === null ? 'fresh' : 'saved')
  const [savedAt, setSavedAt] = useState(start.saved_at)
  const [reason, setReason] = useState('')
  const latest = useRef(text)
  const saved = useRef(text)
  const files = useRef<string[]>([])
  const stopped = useRef(false)
  const gone = useRef(false)
  const running = useRef<Promise<boolean> | null>(null)
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined)

  const save = async (): Promise<boolean> => {
    const sent = latest.current
    if (stopped.current || sent === saved.current) return true
    const sending = files.current
    setStatus('saving')
    const { data, errors } = await call('put', `/pages/${id}/draft`, { title: sent.title, doc: sent.doc ?? EMPTY }, { files: sending })
    const failure = Object.values(errors)[0] ?? (data === undefined ? '' : undefined)
    if (failure !== undefined) {
      setReason(told(failure))
      setStatus('failed')
      if (told(failure) === '' && !gone.current) {
        clearTimeout(timer.current)
        timer.current = setTimeout(() => void flush(), AGAIN)
      }
      return false
    }
    saved.current = sent
    files.current = files.current.filter((file) => !sending.includes(file))
    setSavedAt((data as { saved_at: string }).saved_at)
    setStatus(latest.current === sent ? 'saved' : 'unsaved')
    return latest.current === sent ? true : save()
  }

  const flush = async (): Promise<boolean> => {
    clearTimeout(timer.current)
    if (running.current) await running.current
    running.current = save()
    const done = await running.current
    running.current = null
    return done
  }

  const change = (changes: Partial<Text>) => {
    latest.current = { ...latest.current, ...changes }
    setText(latest.current)
    setStatus('unsaved')
    clearTimeout(timer.current)
    timer.current = setTimeout(() => void flush(), PAUSE)
  }

  useEffect(
    () => () => {
      gone.current = true
      void flush()
    },
    [],
  )

  return {
    ...text,
    doc: text.doc ?? EMPTY,
    status,
    savedAt,
    reason,
    change,
    flush,
    add: (file: string) => {
      files.current = [...files.current, file]
    },
    stop: () => {
      stopped.current = true
      clearTimeout(timer.current)
      return files.current
    },
    resume: () => {
      if (gone.current) return
      stopped.current = false
      if (latest.current !== saved.current) void flush()
    },
  }
}
