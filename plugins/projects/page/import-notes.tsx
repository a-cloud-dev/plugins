import { List, Section } from '@a-cloud/ui'
import { ListItem } from './fitting.tsx'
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
      <List label={title}>
        {told.slice(0, SHOWN).map((entry) => <ListItem key={entry.message} title={t(entry.n > 0 ? 'prj.import.rowAndMore' : 'prj.import.row', entry)} />)}
        {told.length > SHOWN ? <ListItem title={t('prj.import.more', { n: told.length - SHOWN })} /> : null}
      </List>
    </Section>
  )
}
