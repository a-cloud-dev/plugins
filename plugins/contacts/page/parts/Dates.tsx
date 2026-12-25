import { PartRow, usePart } from './Part.tsx'
import { Button, IconButton, Row, Select, Stack, TextField, useState, useT } from '@a-cloud/ui'
import type { Texts } from '../shared/format.ts'
import type { Labeled } from '../shared/types.ts'
import { KindField, blank, removing } from './Rows.tsx'

const two = (value: string): string => value.padStart(2, '0')

type Parts = { day: string; month: string; year: string }

function partsOf(value: string): Parts {
  const [year = '', month = '', day = ''] = value.startsWith('--') ? ['', ...value.slice(2).split('-')] : value.split('-')
  return { day: day.replace(/^0/, ''), month: month.replace(/^0/, ''), year }
}

function dateOf({ day, month, year }: Parts): string {
  if (day + month + year === '') return ''
  return year === '' ? `--${two(month)}-${two(day)}` : `${year.padStart(4, '0')}-${two(month)}-${two(day)}`
}

const months = (t: Texts) => Array.from({ length: 12 }, (_, at) => ({ value: String(at + 1), label: new Intl.DateTimeFormat(t('locale'), { month: 'long' }).format(new Date(2000, at, 15)) }))
const days = Array.from({ length: 31 }, (_, at) => ({ value: String(at + 1), label: String(at + 1) }))

export function DayField({ label, value, error, onChange }: { label: string; value: string; error?: string; onChange: (value: string) => void }) {
  const t = useT()
  const [parts, setParts] = useState(partsOf(value))
  const put = (change: Partial<Parts>) => {
    const next = { ...parts, ...change }
    setParts(next)
    onChange(dateOf(next))
  }
  return (
    <Row gap={2} align="start">
      <Select label={`${label}, ${t('date.day')}`} value={parts.day} options={[{ value: '', label: '–' }, ...days]} onChange={(day) => put({ day })} />
      <Select label={t('date.month')} value={parts.month} options={[{ value: '', label: '–' }, ...months(t)]} onChange={(month) => put({ month })} />
      <Stack>
        <TextField label={t('date.year')} value={parts.year} maxLength={4} error={error} onChange={(year) => put({ year: year.replace(/\D/g, '') })} />
      </Stack>
    </Row>
  )
}

export function DateRows({ entries, error, onChange }: { entries: Labeled[]; error?: string; onChange: (entries: Labeled[]) => void }) {
  const t = useT()
  const part = usePart(entries.length)
  const put = (at: number, change: Partial<Labeled>) => onChange(entries.map((entry, index) => (index === at ? { ...entry, ...change } : entry)))
  return (
    <Stack gap={2}>
      {entries.map((entry, at) => part.holds(at) ? (
        <Row key={`${at}:${entries.length}`} gap={2} align="start" wrap>
          <DayField label={t('field.date')} value={entry.value} error={at === 0 ? error : undefined} onChange={(value) => put(at, { value })} />
          <Row gap={2} align="start">
            <KindField group="dates" label={entry.label} onChange={(label) => put(at, { label })} />
            <IconButton icon="close" label={removing(t, t('field.date'), entry.value)} onPress={() => onChange(entries.filter((_, index) => index !== at))} />
          </Row>
        </Row>
      ) : null)}
      <PartRow label={t('field.date')} total={entries.length} part={part} />
      <Row>
        <Button variant="text" onPress={() => onChange([...entries, blank('dates', entries)])}>
          {`+ ${t('field.date')}`}
        </Button>
      </Row>
    </Stack>
  )
}
