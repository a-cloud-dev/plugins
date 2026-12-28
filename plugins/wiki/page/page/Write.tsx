import { Avatar, Button, Hotkey, RichText, Row, Stack, StatusChip, useRef, useRemember, useState, useT, type Doc } from '@a-cloud/ui'
import { isBlank } from '../shared/doc.ts'
import { useMentions, withMentions, withoutMentions } from '../shared/people.ts'
import type { Passage } from '../shared/types.ts'

const MOST = 20

export type Note = { id: string; doc: Doc; people: Record<string, number>; about: Passage | null }

export const kept = (notes: Note[], note: Note): Note[] => [...notes.filter((one) => one.id !== note.id), note].slice(-MOST)

export function useNotes() {
  const [notes, remember] = useRemember<Note[]>([], 'notes')
  const latest = useRef(notes)
  const [active, setActive] = useState<string | null>(null)
  const set = (next: Note[]) => {
    latest.current = next
    remember(next)
  }
  return {
    active,
    open: setActive,
    find: (id: string) => notes.find((one) => one.id === id),
    holds: (id: string) => active === id || notes.some((one) => one.id === id),
    put: (note: Note) => set(kept(latest.current, note)),
    drop: (id: string) => set(latest.current.filter((one) => one.id !== id)),
    close: () => setActive(null),
  }
}

export type Notes = ReturnType<typeof useNotes>

type Props = { id: string; label: string; send: string; notes: Notes; me?: string; value?: Doc; about?: Passage | null; onSend: (body: Doc) => Promise<boolean> }

function Editor({ id, label, send, notes, value, about, onSend }: Props) {
  const t = useT()
  const note = notes.find(id)
  const { found, known, onSearch } = useMentions(note?.people)
  const [start] = useState(() => (value ? withoutMentions(value, known) : null))
  const [busy, setBusy] = useState(false)
  const doc = note?.doc ?? start
  const done = () => {
    notes.drop(id)
    notes.close()
  }
  const submit = async () => {
    if (busy || doc === null || isBlank(doc)) return
    setBusy(true)
    const sent = await onSend(withMentions(doc, known))
    setBusy(false)
    if (sent) done()
  }
  const change = (next: Doc | null) => {
    if (next === null || (value === undefined && isBlank(next))) notes.drop(id)
    else notes.put({ id, doc: next, people: Object.fromEntries(known), about: about ?? null })
  }
  return (
    <Stack gap={2}>
      <RichText variant="field" tools="below" label={label} value={doc} autoFocus found={found} onChange={change} onSearch={onSearch} />
      <Hotkey keys="mod+enter" label={send} onPress={() => void submit()} />
      <Row gap={2}>
        <Button variant="filled" disabled={busy || doc === null || isBlank(doc)} onPress={() => void submit()}>
          {send}
        </Button>
        <Button onPress={done}>{t('cancel')}</Button>
      </Row>
    </Stack>
  )
}

export function Write(props: Props) {
  const t = useT()
  const { id, label, me, notes } = props
  if (notes.active === id) return <Editor key={id} {...props} />
  return (
    <Row gap={2}>
      {me === undefined ? null : <Avatar name={me} />}
      <Button onPress={() => notes.open(id)}>{label}</Button>
      {notes.find(id) ? <StatusChip label={t('comments.draft')} signal="amber" outlined /> : null}
    </Row>
  )
}
