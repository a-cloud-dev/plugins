import { Button, Callout, MultiSelectField, NameField, Popover, Row, Section, Stack, StatusChip, Tag, Text, TextField, useRemember, useState, useT, useVisit } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { fill, fits, short } from '../shared/format.ts'
import { split } from '../shared/labels.ts'
import type { Fields, FrameData, Person } from '../shared/types.ts'

type Props = { frame: FrameData; person: Person; act: Act }

const saving = (person: Person, act: Act) => (patch: Partial<Fields>) => act.run('put', `/c/${person.id}`, { patch, version: person.version })

export function Labels({ frame, person, act }: Props) {
  const t = useT()
  const { labels } = person.fields
  const { usable, foreign } = split(labels)
  const names = [...new Set([...frame.labels.map((label) => label.name), ...usable])]
  const save = (next: string[]) => void saving(person, act)({ labels: [...next, ...foreign] })
  const create = (name: string) => {
    const wanted = name.trim()
    const known = names.find((one) => one.toLowerCase() === wanted.toLowerCase()) ?? wanted
    if (wanted !== '' && !labels.includes(known)) save([...usable, known])
  }
  return (
    <Row gap={1} wrap>
      {labels.map((label) => (
        <Tag key={label} label={short(label, 100)} />
      ))}
      {person.can_write ? (
        <Popover label={t(labels.length === 0 ? 'label.add' : 'nav.labels')}>
          <Stack gap={2}>
            <NameField key={names.length} label={t('label.new')} placeholder={t('label.new')} onSave={create} onCancel={() => undefined} />
            {names.length > 0 ? <MultiSelectField label={t('nav.labels')} values={usable} options={names.slice(0, 500).map((name) => ({ value: name, label: name }))} onChange={save} /> : null}
          </Stack>
        </Popover>
      ) : null}
      {person.can_write ? null : <StatusChip label={t('readonly')} />}
      {person.hidden ? <StatusChip label={t('hidden')} /> : null}
    </Row>
  )
}

function NoteClash({ theirs, onMine, onTheirs }: { theirs: string; onMine: () => void; onTheirs: () => void }) {
  const t = useT()
  return (
    <Callout tone="warning" title={t('clash')}>
      <Stack gap={2}>
        <Text>{fill(t('clash.theirs'), { text: short(theirs, 19_000) })}</Text>
        <Row gap={2} wrap>
          <Button onPress={onMine}>{t('clash.mine')}</Button>
          <Button variant="text" onPress={onTheirs}>
            {t('clash.keep')}
          </Button>
        </Row>
      </Stack>
    </Callout>
  )
}

type Note = { person: number; before: string; text: string }

const MOST_REMEMBERED = 40_000

function useNote({ id, can_write }: Person) {
  const [remembered, remember] = useRemember<string>('', 'note')
  const earlier = remembered === '' ? null : (JSON.parse(remembered) as Note)
  const [note, setNote] = useState<Note | null>(can_write && earlier?.person === id ? earlier : null)
  const put = (next: Note | null) => {
    setNote(next)
    const text = next === null || next.text === next.before ? '' : JSON.stringify(next)
    remember(text.length > MOST_REMEMBERED ? '' : text)
  }
  return { note, put }
}

export function Notes({ person, act }: Omit<Props, 'frame'>) {
  const t = useT()
  const { note, put } = useNote(person)
  const { notes } = person.fields
  const visit = useVisit()
  const start = () => put({ person: person.id, before: notes, text: notes })
  const stop = () => put(null)
  if (note === null && notes === '')
    return person.can_write ? (
      <Row>
        <Button variant="text" onPress={start}>
          {t('notes.add')}
        </Button>
      </Row>
    ) : null
  if (note === null)
    return (
      <Section title={t('field.notes')} actions={person.can_write && fits(notes) ? [{ id: 'edit', label: t('edit') }] : undefined} onAction={start}>
        <Stack gap={1}>
          {notes.split('\n').map((line, at) => (
            <Text key={at}>{short(line, 20_000) || ' '}</Text>
          ))}
        </Stack>
      </Section>
    )
  const keep = (text: string) => put({ ...note, text })
  const save = async (next: string) => {
    keep(next)
    if (next !== notes && !(await saving(person, act)({ notes: next }))) return void visit('get', `/c/${person.id}`)
    stop()
  }
  const isOld = notes !== note.before
  const isClash = note.text !== note.before && !act.busy && isOld
  return (
    <Stack gap={2}>
      <TextField label={t('field.notes')} multiline autoFocus value={note.text} onChange={keep} onCommit={(next) => (isOld ? keep(next) : void save(next))} />
      {isClash ? <NoteClash theirs={notes} onMine={() => void save(note.text)} onTheirs={stop} /> : null}
    </Stack>
  )
}
