import { Button, Hotkey, RichText, Row, Stack, useRef, useRemember, useState, useT, type Doc } from '@a-cloud/ui'
import { isBlank } from '../shared/doc.ts'
import { useMentions } from '../shared/people.ts'
import type { Passage } from '../shared/types.ts'

const MOST = 20

export type Note = { id: string; doc: Doc; about: Passage | null }

export const kept = (notes: Note[], note: Note): Note[] => [...notes.filter((one) => one.id !== note.id), note].slice(-MOST)

export function useNotes() {
  const [notes, remember] = useRemember<Note[]>([], 'notes')
  const latest = useRef(notes)
  const [active, setActive] = useState<string | null>(null)
  const [last, setLast] = useState<string | null>(null)
  const set = (next: Note[]) => {
    latest.current = next
    remember(next)
  }
  return {
    active,
    last,
    open: setActive,
    find: (id: string) => notes.find((one) => one.id === id),
    holds: (id: string) => active === id || notes.some((one) => one.id === id),
    put: (note: Note) => {
      setLast(note.id)
      set(kept(latest.current, note))
    },
    drop: (id: string) => set(latest.current.filter((one) => one.id !== id)),
    close: () => setActive(null),
  }
}

export type Notes = ReturnType<typeof useNotes>

type Props = { id: string; label: string; send: string; notes: Notes; value?: Doc; about?: Passage | null; onSend: (body: Doc) => Promise<boolean>; onCancel?: () => void }

export function Write({ id, label, send, notes, value, about = null, onSend, onCancel }: Props) {
  const t = useT()
  const { found, onSearch } = useMentions()
  const [busy, setBusy] = useState(false)
  const doc = notes.find(id)?.doc ?? value ?? null
  const isEmpty = doc === null || isBlank(doc)
  const isOpen = notes.active === id
  const done = () => {
    notes.drop(id)
    notes.close()
  }
  const submit = async () => {
    if (busy || doc === null || isBlank(doc)) return
    setBusy(true)
    const sent = await onSend(doc)
    setBusy(false)
    if (sent) done()
  }
  const change = (next: Doc | null) => {
    if (next === null || (value === undefined && isBlank(next))) notes.drop(id)
    else notes.put({ id, doc: next, about })
  }
  const cancel = () => {
    done()
    onCancel?.()
  }
  return (
    <Stack gap={2}>
      <RichText key={`${isOpen}:${about?.quote ?? ''}`} variant="field" tools="marked" label={label} placeholder={label} value={doc} autoFocus={isOpen} found={found} onChange={change} onSearch={onSearch} />
      {notes.last === id && !isEmpty ? <Hotkey keys="mod+enter" label={send} onPress={() => void submit()} /> : null}
      {isEmpty && !isOpen ? null : (
        <Row gap={2}>
          <Button variant="filled" disabled={busy || isEmpty} onPress={() => void submit()}>
            {send}
          </Button>
          <Button onPress={cancel}>{t('cancel')}</Button>
        </Row>
      )}
    </Stack>
  )
}
