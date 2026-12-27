import { useEffect, useRef, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { isAddress } from '../shared/people.ts'
import { fill } from '../shared/format.ts'
import type { Contact, Kept } from '../shared/types.ts'
import type { Begun } from './windows.ts'
import type { Writing } from './writing.ts'

const PAUSE = 700
const LONGEST = 2000
const AGAIN = 4000
const RAREST = 60000

type Stored = { draft: string; line: string; files: Kept[]; split: boolean; lost: string[] }
export type SaveState = 'clean' | 'dirty' | 'saving' | 'saved'
export type Held = ReturnType<typeof useHeld>

const newKey = (): string => `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 12)}`

const isReached = ({ address }: Contact) => isAddress(address)

const written = (held: Writing, drive: string[]) => ({
  key: newKey(),
  draft: held.draft,
  line: held.line,
  from: held.from,
  to: held.to.filter(isReached),
  cc: held.cc.filter(isReached),
  bcc: held.bcc.filter(isReached),
  subject: held.subject,
  body: held.body,
  quote: held.quote,
  kept: held.kept,
  drive,
})

function useHeld(begun: Begun | null) {
  const [writing, setWriting] = useState<Writing | null>(begun?.writing ?? null)
  const [version, setVersion] = useState(0)
  const [state, setState] = useState<SaveState>(begun?.isChanged ? 'dirty' : 'clean')
  const [uploads, setUploads] = useState(0)
  const latest = useRef<Writing | null>(null)
  const files = useRef<string[]>(begun?.files ?? [])
  const drive = useRef<string[]>(begun?.drive ?? [])
  const changed = useRef(0)
  const dropped = useRef<string[]>([])
  const stored = useRef<Stored | null>(null)
  latest.current = writing

  const put = (next: Writing | null) => {
    latest.current = next
    setWriting(next)
  }
  const redraw = () => setVersion((count) => count + 1)
  const start = (next: Writing) => {
    files.current = []
    drive.current = []
    changed.current = 0
    stored.current = null
    put(next)
    redraw()
    setState('clean')
  }
  const touch = (next: Writing) => {
    put(next)
    changed.current += 1
    setState('dirty')
  }
  const count = () => (latest.current?.kept.length ?? 0) + files.current.length + drive.current.length
  return { writing, version, state, setState, uploads, setUploads, latest, files, drive, changed, dropped, stored, put, redraw, start, touch, count }
}

function useSaving(held: Held, teller: Teller) {
  const t = useT()
  const running = useRef<Promise<boolean> | null>(null)
  const failed = useRef({ times: 0, until: 0 })
  const [failures, setFailures] = useState(0)
  const { latest, files, drive, changed, dropped, stored, put, setState, setUploads } = held
  const merged = (typed: Writing, answer: Stored): Writing => ({ ...typed, draft: answer.draft, line: answer.line, kept: answer.files.filter((file) => !dropped.current.includes(file.name)) })

  const saveNow = async (): Promise<boolean> => {
    if (!latest.current) return true
    const mark = changed.current
    const [own, taken] = [files.current, drive.current]
    setState('saving')
    stored.current = null
    const answer = await teller.ask<Stored>('post', post('/drafts'), written(latest.current, taken), { files: own })
    if (answer === null) {
      const times = failed.current.times + 1
      failed.current = { times, until: Date.now() + Math.min(RAREST, AGAIN * 2 ** (times - 1)) }
      setFailures((count) => count + 1)
      setState('dirty')
      return false
    }
    failed.current = { times: 0, until: 0 }
    files.current = files.current.filter((id) => !own.includes(id))
    drive.current = drive.current.filter((id) => !taken.includes(id))
    if (own.length > 0) setUploads((count) => count + 1)
    stored.current = answer
    if (latest.current) put(merged(latest.current, answer))
    dropped.current = []
    if (answer.split) teller.say(answer.lost.length > 0 ? fill(t('draft.split.without'), { names: answer.lost.join(', ') }) : t('draft.split'))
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
  return { running, merged, save, failed, failures }
}

export function useDraft(teller: Teller, begun: Begun | null) {
  const held = useHeld(begun)
  const saving = useSaving(held, teller)
  const since = useRef(0)
  useEffect(() => {
    if (held.state !== 'dirty') {
      since.current = 0
      return
    }
    since.current ||= Date.now()
    const left = since.current + LONGEST - Date.now()
    const timer = setTimeout(() => void saving.save(), Math.max(0, Math.min(PAUSE, left), saving.failed.current.until - Date.now()))
    return () => clearTimeout(timer)
  }, [held.writing, held.state, saving.failures])
  return { ...held, ...saving, written }
}

export type DraftBox = ReturnType<typeof useDraft>
