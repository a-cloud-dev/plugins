import { Button, CommandPicker, IconButton, Row, Select, Stack, TextField, useState, useT } from '@a-cloud/ui'
import { KINDS, isKnown, labelName } from '../shared/people.ts'
import type { Labeled } from '../shared/types.ts'

export type ListName = 'emails' | 'phones' | 'sites' | 'chats' | 'relations' | 'custom'
type Kind = { group: string; label: string; onChange: (label: string) => void }

const OWN = '+own'

export function KindField({ group, label, onChange }: Kind) {
  const t = useT()
  const known = KINDS[group] ?? []
  const [writing, write] = useState(false)
  const all = label === '' || known.includes(label) ? known : [...known, label]
  if (group === 'custom' || writing)
    return <TextField label={t('field.kind')} value={isKnown(label) && writing ? '' : label} maxLength={100} onChange={onChange} />
  return (
    <Row>
      <Select
        label={t('field.kind')}
        value={label}
        options={[{ value: '', label: t('kind.none') }, ...all.map((value) => ({ value, label: labelName(t, value) })), { value: OWN, label: t('kind.own') }]}
        onChange={(value) => (value === OWN ? write(true) : onChange(value))}
      />
    </Row>
  )
}

type Props = { name: ListName; label: string; entries: Labeled[]; error?: string; onChange: (entries: Labeled[]) => void }

export const blank = (name: string, held: Labeled[]): Labeled => {
  const used = new Set(held.map((entry) => entry.label))
  return { label: (KINDS[name] ?? []).find((kind) => !used.has(kind) && kind !== 'other') ?? '', value: '' }
}

export function Rows({ name, label, entries, error, onChange }: Props) {
  const t = useT()
  const put = (at: number, change: Partial<Labeled>) => onChange(entries.map((entry, index) => (index === at ? { ...entry, ...change } : entry)))
  return (
    <Stack gap={2}>
      {entries.map((entry, at) => (
        <Row key={at} gap={2} align="start">
          <Stack>
            <TextField label={label} value={entry.value} maxLength={1000} error={at === 0 ? error : undefined} onChange={(value) => put(at, { value })} />
          </Stack>
          <KindField group={name} label={entry.label} onChange={(kind) => put(at, { label: kind })} />
          <IconButton icon="close" label={t('remove')} onPress={() => onChange(entries.filter((_, index) => index !== at))} />
        </Row>
      ))}
      <Row>
        <Button variant="text" onPress={() => onChange([...entries, blank(name, entries)])}>
          {`+ ${label}`}
        </Button>
      </Row>
    </Stack>
  )
}

type Add = { left: { id: string; label: string }[]; onAdd: (id: string) => void }

export function AddField({ left, onAdd }: Add) {
  const t = useT()
  const [open, setOpen] = useState(false)
  if (left.length === 0) return null
  return (
    <Row>
      <Button onPress={() => setOpen(true)}>{t('field.add')}</Button>
      <CommandPicker label={t('field.add')} open={open} options={left} onChoose={onAdd} onClose={() => setOpen(false)} />
    </Row>
  )
}
