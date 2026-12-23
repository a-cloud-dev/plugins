import { Button, MultiSelectField, Popover, Row, Section, Stack, StatusChip, Tag, Text, TextField, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import type { Fields, FrameData, Person } from '../shared/types.ts'

type Props = { frame: FrameData; person: Person; act: Act }

const saving = (person: Person, act: Act) => (patch: Partial<Fields>) => act.run('put', `/c/${person.id}`, { patch, version: person.version })

export function Labels({ frame, person, act }: Props) {
  const t = useT()
  const { labels } = person.fields
  const names = [...new Set([...frame.labels.map((label) => label.name), ...labels])]
  const canChange = person.can_write && names.length > 0
  if (labels.length === 0 && !canChange && person.can_write) return null
  return (
    <Row gap={1} wrap>
      {labels.map((label) => (
        <Tag key={label} label={label.slice(0, 100)} />
      ))}
      {canChange ? (
        <Popover label={t(labels.length === 0 ? 'label.add' : 'nav.labels')}>
          <MultiSelectField label={t('nav.labels')} values={labels.slice(0, 100)} options={names.slice(0, 500).map((name) => ({ value: name, label: name }))} onChange={(next) => void saving(person, act)({ labels: next })} />
        </Popover>
      ) : null}
      {person.can_write ? null : <StatusChip label={t('readonly')} />}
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
