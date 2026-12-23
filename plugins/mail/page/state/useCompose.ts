import { useT, type Doc } from '@a-cloud/ui'
import { get, remove } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import type { Conversation, Draft, Frame, Message } from '../shared/types.ts'
import { useDraft, type SaveState } from './useDraft.ts'
import { useSending } from './useSending.ts'
import { NOWHERE, answered, forwarded, fresh, isBlank, resumed, type Writing } from './writing.ts'

type Upload = { id: string; name: string; size: number }

export type Compose = {
  writing: Writing | null
  version: number
  state: SaveState
  uploads: number
  fileCount: () => number
  set: (changes: Partial<Writing>) => void
  setBody: (body: Doc) => void
  attach: (files: Upload[]) => void
  attachDrive: (id: number) => void
  begin: (to?: string) => void
  answer: (open: Conversation, message: Message, kind: 'reply' | 'all' | 'forward', isSeen: boolean) => void
  resume: (draft: string) => Promise<void>
  close: () => Promise<void>
  discard: () => Promise<void>
  send: (at: Date | null) => Promise<boolean>
}

type Changing = Pick<Compose, 'set' | 'setBody' | 'attach' | 'attachDrive'>

function changing({ latest, running, dropped, files, drive, touch, redraw }: ReturnType<typeof useDraft>): Changing {
  return {
    set: (changes) => {
      const held = latest.current
      if (!held) return
      if (changes.kept && running.current) dropped.current = held.kept.filter((file) => !changes.kept?.includes(file)).map((file) => file.name)
      touch({ ...held, ...changes })
      if (changes.body) redraw()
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
  }
}

export function useCompose(frame: Frame, teller: Teller, refresh: () => Promise<void>): Compose {
  const t = useT()
  const box = useDraft(teller)
  const { latest, writing, version, state, uploads } = box

  const settle = async (): Promise<boolean> => {
    const held = latest.current
    if (!held || state === 'clean' || state === 'saved') return true
    const signature = frame.signatures.find((one) => one.id === held.signature)
    if (isBlank(held, signature, box.count())) {
      if (held.draft !== '') await teller.ask('delete', remove(`/drafts/${held.draft}`))
      return true
    }
    if (!(await box.save())) return false
    teller.say(t('draft.kept'))
    return true
  }
  const replace = async (next: Writing) => {
    if (await settle()) box.start(next)
  }
  const resume = async (id: string) => {
    if (latest.current?.draft === id) return
    const draft = await teller.ask<Draft>('get', get(`/drafts/${id}`))
    if (draft !== null) await replace(resumed(frame, draft))
  }
  const close = async () => {
    if (!(await settle())) return
    box.put(null)
    await refresh()
  }
  const discard = async () => {
    if (box.running.current) await box.running.current
    const held = latest.current
    if (!held) return
    box.put(null)
    if (held.draft !== '' && (await teller.ask('delete', remove(`/drafts/${held.draft}`))) === null) {
      if (latest.current === null) box.put(held)
      return
    }
    teller.say(t('draft.gone'))
    await refresh()
  }
  const begin = (to = '') => void replace(fresh(frame, to))
  const answer: Compose['answer'] = (open, message, kind, isSeen) => {
    const next = kind === 'forward' ? forwarded(t, frame, open, message) : answered(t, frame, open, message, kind === 'all')
    void replace(isSeen ? next : { ...next, below: NOWHERE })
  }
  const send = useSending({ box, teller, refresh, resume })
  return { writing, version, state, uploads, fileCount: box.count, ...changing(box), begin, answer, resume, close, discard, send }
}
