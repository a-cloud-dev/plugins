import { Section, Stack, Text } from '@a-cloud/ui'
import { useText } from './model.ts'

const SHOWN = 50

export type Note = { row: number; message: string }

export function gathered(notes: Note[]): (Note & { n: number })[] {
  const found = new Map<string, Note & { n: number }>()
  for (const note of notes) {
    const held = found.get(note.message)
    if (held) held.n += 1
    else found.set(note.message, { ...note, n: 0 })
  }
  return [...found.values()]
}

export function ImportNotes({ title, notes }: { title: string; notes: Note[] }) {
  const t = useText()
  const told = gathered(notes)
  if (told.length === 0) return null
  return (
    <Section title={title}>
      <Stack gap={2}>
        {told.slice(0, SHOWN).map((entry) => <Text key={entry.message}>{entry.row === 0 ? entry.message : t(entry.n > 0 ? 'prj.import.rowAndMore' : 'prj.import.row', entry)}</Text>)}
        {told.length > SHOWN ? <Text tone="muted">{t('prj.import.more', { n: told.length - SHOWN })}</Text> : null}
      </Stack>
    </Section>
  )
}
