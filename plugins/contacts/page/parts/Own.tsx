import { Button, MultiSelectField, NameField, Popover, Row, Section, Stack, StatusChip, Tag, Text, TextField, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import type { Fields, FrameData, Person } from '../shared/types.ts'

type Props = { frame: FrameData; person: Person; act: Act }

const saving = (person: Person, act: Act) => (patch: Partial<Fields>) => act.run('put', `/c/${person.id}`, { patch, version: person.version })

export function Labels({ frame, person, act }: Props) {
  const t = useT()
  const { labels } = person.fields
  const names = [...new Set([...frame.labels.map((label) => label.name), ...labels])]
  const save = (next: string[]) => void saving(person, act)({ labels: next })
  const create = (name: string) => {
    const wanted = name.trim()
    const known = names.find((one) => one.toLowerCase() === wanted.toLowerCase()) ?? wanted
    if (wanted !== '' && !labels.includes(known)) save([...labels, known])
  }
  return (
    <Row gap={1} wrap>
      {labels.map((label) => (
        <Tag key={label} label={label.slice(0, 100)} />
      ))}
      {person.can_write ? (
        <Popover label={t(labels.length === 0 ? 'label.add' : 'nav.labels')}>
          <Stack gap={2}>
            <NameField key={names.length} label={t('label.new')} placeholder={t('label.new')} onSave={create} onCancel={() => undefined} />
            {names.length > 0 ? <MultiSelectField label={t('nav.labels')} values={labels.slice(0, 100)} options={names.slice(0, 500).map((name) => ({ value: name, label: name }))} onChange={save} /> : null}
          </Stack>
        </Popover>
      ) : null}
      {person.can_write ? null : <StatusChip label={t('readonly')} />}
      {person.hidden ? <StatusChip label={t('hidden')} /> : null}
    </Row>
  )
}

export function Notes({ person, act }: Omit<Props, 'frame'>) {
  const t = useT()
  const [writing, write] = useState(false)
  const [draft, keep] = useState<string | null>(null)
  const { notes } = person.fields
  if (!writing && notes === '')
    return person.can_write ? (
      <Row>
        <Button variant="text" onPress={() => write(true)}>
          {t('notes.add')}
        </Button>
      </Row>
    ) : null
  if (!writing)
    return (
      <Section title={t('field.notes')} actions={person.can_write ? [{ id: 'edit', label: t('edit') }] : undefined} onAction={() => write(true)}>
        <Stack gap={1}>
          {notes.split('\n').map((line, at) => (
            <Text key={at}>{line || ' '}</Text>
          ))}
        </Stack>
      </Section>
    )
  const save = async (next: string) => {
    keep(next)
    if (next !== notes && !(await saving(person, act)({ notes: next }))) return
    keep(null)
    write(false)
  }
  return <TextField label={t('field.notes')} multiline autoFocus value={draft ?? notes} onCommit={(next) => void save(next)} />
}
