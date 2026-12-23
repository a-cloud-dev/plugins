import { Button, IconButton, Row, Stack, TextField, useT } from '@a-cloud/ui'
import type { Address } from '../shared/types.ts'
import { KindField } from './Rows.tsx'

const EMPTY: Address = { label: 'home', street: '', extended: '', city: '', region: '', code: '', country: '' }

export function Addresses({ entries, onChange }: { entries: Address[]; onChange: (entries: Address[]) => void }) {
  const t = useT()
  const put = (at: number, change: Partial<Address>) => onChange(entries.map((entry, index) => (index === at ? { ...entry, ...change } : entry)))
  const field = (entry: Address, at: number, name: Exclude<keyof Address, 'label'>) => <TextField label={t(`address.${name}`)} value={entry[name]} maxLength={500} onChange={(value) => put(at, { [name]: value })} />
  return (
    <Stack gap={3}>
      {entries.map((entry, at) => (
        <Stack key={at} gap={2}>
          <Row gap={2} align="start">
            {field(entry, at, 'street')}
            <KindField group="addresses" label={entry.label} onChange={(label) => put(at, { label })} />
            <IconButton icon="close" label={t('remove')} onPress={() => onChange(entries.filter((_, index) => index !== at))} />
          </Row>
          {field(entry, at, 'extended')}
          <Row gap={2} align="start">
            {field(entry, at, 'code')}
            {field(entry, at, 'city')}
          </Row>
          <Row gap={2} align="start">
            {field(entry, at, 'region')}
            {field(entry, at, 'country')}
          </Row>
        </Stack>
      ))}
      <Row>
        <Button variant="text" onPress={() => onChange([...entries, { ...EMPTY, label: entries.length === 0 ? 'home' : 'work' }])}>
          {`+ ${t('field.address')}`}
        </Button>
      </Row>
    </Stack>
  )
}
