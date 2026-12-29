import { Button, Row, Section, Select, Spacer, Stack, Text, useState } from '@a-cloud/ui'
import type { Kind } from './import-asked.tsx'
import type { Note } from './import-notes.tsx'
import { useText } from './model.ts'

const FIELDS = ['summary', 'description', 'type', 'status', 'priority', 'assignee', 'labels', 'points', 'start', 'due', 'parent', 'parent name', 'id', 'key', 'completed', 'comment', 'reporter', 'created', 'updated', 'resolved', 'sprint', 'components', 'versions', 'affected', 'resolution', 'original', 'remaining', 'work', 'link', 'attachment', 'own'] as const

type Field = (typeof FIELDS)[number]

export type Column = { title: string; field: string; example: string }
export type Found = { columns: Column[]; rows: number; strangers: string[]; notes: Note[]; types: Kind[]; openDate: string | null }

const TEXTS = {
  summary: 'prj.field.summary',
  description: 'prj.description',
  type: 'prj.field.type',
  status: 'prj.field.status',
  priority: 'prj.field.priority',
  assignee: 'prj.field.assignee',
  labels: 'prj.field.labels',
  points: 'prj.field.points',
  start: 'prj.field.startDate',
  due: 'prj.field.dueDate',
  parent: 'prj.field.parent',
  'parent name': 'prj.import.parentName',
  id: 'prj.import.id',
  key: 'prj.import.key',
  completed: 'prj.import.completed',
  comment: 'prj.import.comment',
  reporter: 'prj.field.reporter',
  created: 'prj.import.created',
  updated: 'prj.import.updated',
  resolved: 'prj.import.resolved',
  sprint: 'prj.field.sprint',
  components: 'prj.field.components',
  versions: 'prj.field.versions',
  affected: 'prj.field.affectedVersions',
  resolution: 'prj.field.resolution',
  original: 'prj.field.estimate',
  remaining: 'prj.import.remaining',
  work: 'prj.import.work',
  link: 'prj.import.link',
  attachment: 'prj.import.attachment',
  own: 'prj.import.own',
} as const satisfies Record<Field, string>

export const isNamed = ({ columns }: Pick<Found, 'columns'>) => columns.length === 0 || columns.some((column) => column.field === 'summary')

export const isReady = (found: Found) => isNamed(found) && found.openDate === null

export function ImportColumns({ found, disabled, onChange }: { found: Found; disabled: boolean; onChange: (columns: Column[]) => void }) {
  const t = useText()
  const [opened, setOpened] = useState(!isNamed(found))
  const { columns, rows } = found
  const known = columns.filter((column) => column.field !== '')
  if (columns.length === 0) return <Text>{t('prj.import.rows', { n: rows })}</Text>
  const options = [{ value: '', label: t('prj.import.ignore') }, ...FIELDS.map((field) => ({ value: field, label: t(TEXTS[field]) }))]
  const change = (title: string, field: string) => onChange(columns.map((column) => (column.title === title ? { ...column, field } : column)))
  if (!opened) {
    return (
      <Row gap={2}>
        <Text>{t('prj.import.used', { n: known.length, all: columns.length })}</Text>
        <Spacer />
        <Button disabled={disabled} onPress={() => setOpened(true)}>{t('prj.import.choose')}</Button>
      </Row>
    )
  }
  return (
    <Section title={t('prj.import.columns')} hint={t(isNamed(found) ? 'prj.import.columnsHint' : 'prj.import.needed')}>
      <Stack gap={3}>
        {columns.map((column) => (
          <Row key={column.title} gap={2}>
            <Stack gap={0}>
              <Text>{column.title || '–'}</Text>
              <Text tone="muted" size="small">{column.example}</Text>
            </Stack>
            <Spacer />
            <Select compact label={column.title || '–'} disabled={disabled} value={column.field} options={options} onChange={(field) => change(column.title, field)} />
          </Row>
        ))}
      </Stack>
    </Section>
  )
}
