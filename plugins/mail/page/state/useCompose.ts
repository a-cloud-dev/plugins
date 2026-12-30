import { useT, type Doc } from '@a-cloud/ui'
import { remove } from '../generated.ts'
import { within, type Teller } from '../shared/act.ts'
import { addressTitle, fill } from '../shared/format.ts'
import { isAddress } from '../shared/people.ts'
import type { Conversation, Frame, Message, Sent } from '../shared/types.ts'
import { useDraft, type SaveState } from './useDraft.ts'
import { useSending } from './useSending.ts'
import type { Begun } from './windows.ts'
import { NOWHERE, answered, forwarded, isBlank, type Writing } from './writing.ts'

type Upload = { id: string; name: string; size: number }

export type Compose = {
  writing: Writing | null
  version: number
  state: SaveState
  uploads: number
  fileCount: () => number
  set: (changes: Partial<Writing>) => void
  show: (heads: Partial<Pick<Writing, 'copies' | 'blind' | 'renamed'>>) => void
  setBody: (body: Doc) => void
  attach: (files: Upload[]) => void
  attachDrive: (id: number) => void
  answer: (open: Conversation, message: Message, kind: 'reply' | 'all' | 'forward', isSeen: boolean) => void
  leave: () => Promise<Begun | null>
  close: () => Promise<boolean>
  discard: () => Promise<boolean>
  send: (at: Date | null) => Promise<boolean>
}

type Changing = Pick<Compose, 'set' | 'show' | 'setBody' | 'attach' | 'attachDrive'>

function changing({ latest, running, dropped, files, drive, put, touch, redraw }: ReturnType<typeof useDraft>): Changing {
  return {
    set: (changes) => {
      const held = latest.current
      if (!held) return
      if (changes.kept && running.current) dropped.current = held.kept.filter((file) => !changes.kept?.includes(file)).map((file) => file.name)
      touch({ ...held, ...changes })
      if (changes.body) redraw()
    },
    show: (heads) => {
      if (latest.current) put({ ...latest.current, ...heads })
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

type Uses = { frame: Frame; teller: Teller; refresh: () => Promise<void> | void; begun?: Begun; onSent: (answer: Sent) => void; onDiscard: (start: Begun) => void }

export function useCompose({ frame, teller: given, refresh, begun, onSent, onDiscard }: Uses): Compose {
  const t = useT()
  const teller = within(frame, given)
  const box = useDraft(teller, begun ?? null)
  const { latest, writing, version, state, uploads, files, drive } = box

  const signatureOf = (held: Writing) => frame.signatures.find((one) => one.id === held.signature)
  const settle = async (): Promise<boolean> => {
    const held = latest.current
    if (!held || state === 'clean') return true
    const wrong = [...held.to, ...held.cc, ...held.bcc].find((one) => !isAddress(one.address))
    const told = wrong ? fill(t('draft.kept.without'), { address: addressTitle(wrong.address) }) : t('draft.kept')
    if (state === 'saved') {
      if (wrong) teller.say(told)
      return true
    }
    if (isBlank(held, signatureOf(held), box.count())) {
      if (held.draft !== '') await teller.ask('delete', remove(`/drafts/${held.draft}`))
      return true
    }
    if (!(await box.save())) return false
    teller.say(told)
    return true
  }
  const replace = async (next: Writing) => {
    if (await settle()) box.start(next)
  }
  const leave = async () => {
    if (files.current.length > 0) await box.save()
    if (box.running.current) await box.running.current
    const held = latest.current
    box.put(null)
    return held && { writing: held, files: files.current, drive: drive.current, isChanged: state !== 'clean' && state !== 'saved' }
  }
  const close = async () => {
    if (!(await settle())) return false
    box.put(null)
    await refresh()
    return true
  }
  const discard = async () => {
    if (box.running.current) await box.running.current
    const held = latest.current
    if (!held) return true
    const start = { writing: held, files: files.current, drive: drive.current, isChanged: true }
    const isNothing = isBlank(held, signatureOf(held), box.count())
    box.put(null)
    if (held.draft !== '' && (await teller.ask('delete', remove(`/drafts/${held.draft}`))) === null) {
      if (latest.current === null) box.put(held)
      return false
    }
    if (isNothing) teller.say(t('did.discard.one'))
    else onDiscard(start)
    await refresh()
    return true
  }
  const answer: Compose['answer'] = (open, message, kind, isSeen) => {
    const next = kind === 'forward' ? forwarded(frame, open, message) : answered(frame, open, message, kind === 'all')
    void replace(isSeen ? next : { ...next, below: NOWHERE })
  }
  const send = useSending({ box, teller, refresh, onSent })
  return { writing, version, state, uploads, fileCount: box.count, ...changing(box), answer, leave, close, discard, send }
}
