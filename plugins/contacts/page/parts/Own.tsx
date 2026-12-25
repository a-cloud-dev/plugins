import { Button, Callout, MultiSelectField, NameField, Popover, Row, Section, Stack, StatusChip, Tag, Text, TextField, useState, useT, useVisit } from '@a-cloud/ui'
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

export function Notes({ person, act }: Omit<Props, 'frame'>) {
  const t = useT()
  const [writing, write] = useState(false)
  const [draft, keep] = useState<string | null>(null)
  const { notes } = person.fields
  const [begun, begin] = useState(notes)
  const visit = useVisit()
  const start = () => {
    begin(notes)
    write(true)
  }
  const stop = () => {
    keep(null)
    write(false)
  }
  if (!writing && notes === '')
    return person.can_write ? (
      <Row>
        <Button variant="text" onPress={start}>
          {t('notes.add')}
        </Button>
      </Row>
    ) : null
  if (!writing)
    return (
      <Section title={t('field.notes')} actions={person.can_write && fits(notes) ? [{ id: 'edit', label: t('edit') }] : undefined} onAction={start}>
        <Stack gap={1}>
          {notes.split('\n').map((line, at) => (
            <Text key={at}>{short(line, 20_000) || ' '}</Text>
          ))}
        </Stack>
      </Section>
    )
  const save = async (next: string) => {
    keep(next)
    if (next !== notes && !(await saving(person, act)({ notes: next }))) return void visit('get', `/c/${person.id}`)
    stop()
  }
  const isOld = notes !== begun
  const isClash = draft !== null && !act.busy && isOld
  return (
    <Stack gap={2}>
      <TextField label={t('field.notes')} multiline autoFocus value={draft ?? notes} onChange={keep} onCommit={(next) => (isOld ? keep(next) : void save(next))} />
      {isClash ? <NoteClash theirs={notes} onMine={() => void save(draft)} onTheirs={stop} /> : null}
    </Stack>
  )
}
