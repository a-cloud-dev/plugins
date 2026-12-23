import { useEffect, useRef, useState, useT, type Doc } from '@a-cloud/ui'
import { get, post, remove } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { fill, soon } from '../shared/format.ts'
import { readAll } from '../shared/people.ts'
import type { Conversation, Draft, Frame, Kept, Message, Sent } from '../shared/types.ts'
import { answered, forwarded, fresh, isBlank, resumed, type Writing } from './writing.ts'

const PAUSE = 2000
type Stored = { draft: string; files: Kept[] }
type Upload = { id: string; name: string; size: number }

export type Compose = {
  writing: Writing | null
  version: number
  state: 'clean' | 'dirty' | 'saving' | 'saved'
  uploads: number
  fileCount: () => number
  set: (changes: Partial<Writing>) => void
  setBody: (body: Doc) => void
  attach: (files: Upload[]) => void
  attachDrive: (id: number) => void
  begin: (to?: string) => void
  answer: (open: Conversation, message: Message, kind: 'reply' | 'all' | 'forward') => void
  resume: (draft: string) => Promise<void>
  close: () => Promise<void>
  discard: () => Promise<void>
  send: (at: Date | null) => Promise<boolean>
}

const newKey = (): string => `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 12)}`

export function useCompose(frame: Frame, teller: Teller, refresh: () => Promise<void>): Compose {
  const t = useT()
  const [writing, setWriting] = useState<Writing | null>(null)
  const [version, setVersion] = useState(0)
  const [state, setState] = useState<Compose['state']>('clean')
  const [uploads, setUploads] = useState(0)
  const latest = useRef<Writing | null>(null)
  const files = useRef<string[]>([])
  const drive = useRef<string[]>([])
  const changed = useRef(0)
  const running = useRef<Promise<boolean> | null>(null)
  const dropped = useRef<string[]>([])
  const stored = useRef<Stored | null>(null)
  latest.current = writing

  const put = (next: Writing | null) => {
    latest.current = next
    setWriting(next)
  }
  const start = (next: Writing) => {
    files.current = []
    drive.current = []
    changed.current = 0
    stored.current = null
    put(next)
    setVersion((held) => held + 1)
    setState('clean')
  }
  const touch = (next: Writing) => {
    put(next)
    changed.current += 1
    setState('dirty')
  }
  const sent = (held: Writing, taken: string[]) => ({
    key: newKey(),
    draft: held.draft,
    from: held.from,
    to: readAll(held.to),
    cc: readAll(held.cc),
    bcc: readAll(held.bcc),
    subject: held.subject,
    body: held.body,
    quote: held.quote,
    kept: held.kept,
    drive: taken,
  })

  const merged = (held: Writing, answer: Stored): Writing => ({ ...held, draft: answer.draft, kept: answer.files.filter((file) => !dropped.current.includes(file.name)) })
  const saveNow = async (): Promise<boolean> => {
    const held = latest.current
    if (!held) return true
    const mark = changed.current
    const own = files.current
    const taken = drive.current
    setState('saving')
    stored.current = null
    const answer = await teller.ask<Stored>('post', post('/drafts'), sent(held, taken), { files: own })
    if (answer === null) {
      setState('dirty')
      return false
    }
    files.current = files.current.filter((id) => !own.includes(id))
    drive.current = drive.current.filter((id) => !taken.includes(id))
    if (own.length > 0) setUploads((count) => count + 1)
    stored.current = answer
    if (latest.current) put(merged(latest.current, answer))
    dropped.current = []
    setState(changed.current === mark ? 'saved' : 'dirty')
    return true
  }
  const save = async (): Promise<boolean> => {
    if (running.current) await running.current
    running.current = saveNow()
    const done = await running.current
    running.current = null
    return done
  }

  useEffect(() => {
    if (state !== 'dirty') return
    const timer = setTimeout(() => void save(), PAUSE)
    return () => clearTimeout(timer)
  }, [writing, state])

  const signature = () => frame.signatures.find((one) => one.id === latest.current?.signature)
  const settle = async () => {
    const held = latest.current
    if (!held || state === 'clean' || state === 'saved') return
    if (isBlank(held, signature(), held.kept.length + files.current.length + drive.current.length)) {
      if (held.draft !== '') await teller.ask('delete', remove(`/drafts/${held.draft}`))
      return
    }
    if (await save()) teller.say(t('draft.kept'))
  }
  const replace = async (next: Writing) => {
    await settle()
    start(next)
  }
  const resume = async (id: string) => {
    if (latest.current?.draft === id) return
    const draft = await teller.ask<Draft>('get', get(`/drafts/${id}`))
    if (draft !== null) await replace(resumed(frame, draft))
  }

  return {
    writing,
    version,
    state,
    uploads,
    fileCount: () => (latest.current?.kept.length ?? 0) + files.current.length + drive.current.length,
    set: (changes) => {
      const held = latest.current
      if (!held) return
      if (changes.kept && running.current) dropped.current = held.kept.filter((file) => !changes.kept?.includes(file)).map((file) => file.name)
      touch({ ...held, ...changes })
      if (changes.body) setVersion((count) => count + 1)
    },
    setBody: (body) => {
      if (latest.current) touch({ ...latest.current, body })
    },
    attach: (chosen) => {
      files.current = chosen.map((file) => file.id)
      if (latest.current && chosen.length > 0) touch({ ...latest.current })
    },
    attachDrive: (id) => {
      drive.current = [...drive.current, String(id)]
      if (latest.current) touch({ ...latest.current })
    },
    begin: (to = '') => void replace(fresh(frame, to)),
    answer: (open, message, kind) => void replace(kind === 'forward' ? forwarded(t, frame, open, message) : answered(t, frame, open, message, kind === 'all')),
    resume,
    close: async () => {
      await settle()
      put(null)
      await refresh()
    },
    discard: async () => {
      if (running.current) await running.current
      const id = latest.current?.draft ?? ''
      put(null)
      if (id !== '') await teller.ask('delete', remove(`/drafts/${id}`))
      teller.say(t('draft.gone'))
      await refresh()
    },
    send: async (at) => {
      const typed = latest.current
      if (!typed) return false
      const saving = running.current
      put(null)
      teller.say(t('sending'))
      const saved = saving ? await saving : false
      const held = saved && stored.current ? merged(typed, stored.current) : typed
      const [own, taken] = [files.current, drive.current]
      const answer = await teller.ask<Sent>('post', post('/send'), { ...sent(held, taken), send_at: at?.toISOString() ?? null }, { files: own })
      if (answer === null) {
        if (latest.current) {
          await teller.ask('post', post('/drafts'), sent(held, taken), { files: own })
          return false
        }
        put(held)
        setVersion((count) => count + 1)
        setState('dirty')
        return false
      }
      const back = async () => {
        teller.offer(null)
        const found = await teller.ask<{ draft: string }>('post', post('/cancel'), { submission: answer.submission })
        if (found === null) return
        await resume(found.draft)
        await refresh()
      }
      const words = answer.scheduled ? fill(t('sent.later'), { when: soon(t, answer.send_at) }) : t('sent')
      teller.offer({ words, run: back, seconds: answer.scheduled ? 10 : Math.max(answer.undo_seconds - 1, 1) })
      await refresh()
      return true
    },
  }
}
