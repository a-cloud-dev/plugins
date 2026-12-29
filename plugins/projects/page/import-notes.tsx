import { Section, Stack, Text } from '@a-cloud/ui'
import { useAmount, useText } from './model.ts'

const SHOWN = 50

export type Note = { row: number; message: string; n?: number }

export function gathered(notes: Note[]): Required<Note>[] {
  const found = new Map<string, Required<Note>>()
  for (const note of notes) {
    const held = found.get(note.message)
    const { n = 0 } = note
    if (held) held.n += n + 1
    else found.set(note.message, { ...note, n })
  }
  return [...found.values()]
}

export function ImportNotes({ title, notes }: { title: string; notes: Note[] }) {
  const t = useText()
  const count = useAmount()
  const told = gathered(notes)
  if (told.length === 0) return null
  return (
    <Section title={title}>
      <Stack gap={2}>
        {told.slice(0, SHOWN).map((entry) => <Text key={entry.message}>{entry.row === 0 ? entry.message : t(entry.n > 0 ? 'prj.import.rowAndMore' : 'prj.import.row', { ...entry, n: count(entry.n) })}</Text>)}
        {told.length > SHOWN ? <Text tone="muted">{t('prj.import.more', { n: told.length - SHOWN })}</Text> : null}
      </Stack>
    </Section>
  )
}
