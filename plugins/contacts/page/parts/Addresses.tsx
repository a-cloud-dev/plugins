import { Button, IconButton, Row, Stack, TextField, useT } from '@a-cloud/ui'
import type { Address } from '../shared/types.ts'
import { PartRow, useBorn, usePart } from './Part.tsx'
import { KindField, removing } from './Rows.tsx'

const EMPTY: Address = { label: 'home', street: '', extended: '', city: '', region: '', code: '', country: '' }

export function Addresses({ entries, onChange }: { entries: Address[]; onChange: (entries: Address[]) => void }) {
  const t = useT()
  const part = usePart(entries.length)
  const { isBorn, bear } = useBorn(entries.length, false)
  const add = () => {
    bear()
    onChange([...entries, { ...EMPTY, label: entries.length === 0 ? 'home' : 'work' }])
  }
  const put = (at: number, change: Partial<Address>) => onChange(entries.map((entry, index) => (index === at ? { ...entry, ...change } : entry)))
  const field = (entry: Address, at: number, name: Exclude<keyof Address, 'label'>) => <TextField label={t(`address.${name}`)} value={entry[name]} maxLength={500} autoFocus={name === 'street' && isBorn(at)} onChange={(value) => put(at, { [name]: value })} />
  return (
    <Stack gap={3}>
      {entries.map((entry, at) => part.holds(at) ? (
        <Stack key={at} gap={2}>
          <Row gap={2} align="start">
            <Stack>{field(entry, at, 'street')}</Stack>
            <KindField group="addresses" label={entry.label} onChange={(label) => put(at, { label })} />
            <IconButton icon="close" label={removing(t, t('field.address'), entry.street)} onPress={() => onChange(entries.filter((_, index) => index !== at))} />
          </Row>
          {field(entry, at, 'extended')}
          <Row gap={2} align="start">
            <Stack>{field(entry, at, 'code')}</Stack>
            <Stack>{field(entry, at, 'city')}</Stack>
          </Row>
          <Row gap={2} align="start">
            <Stack>{field(entry, at, 'region')}</Stack>
            <Stack>{field(entry, at, 'country')}</Stack>
          </Row>
        </Stack>
      ) : null)}
      <PartRow label={t('field.address')} total={entries.length} part={part} />
      <Row>
        <Button variant="text" onPress={add}>
          {`+ ${t('field.address')}`}
        </Button>
      </Row>
    </Stack>
  )
}
