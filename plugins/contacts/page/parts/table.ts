import type { Mark, Table } from '@a-cloud/ui'
import { link, short, type Texts } from '../shared/format.ts'
import { face, mailPath, phonePath, shownDay, work } from '../shared/people.ts'
import type { Row } from '../shared/types.ts'

type TableProps = Parameters<typeof Table>[0]
type Column = TableProps['columns'][number]
type Line = TableProps['rows'][number]

const PER_PAGE = 100
const SHOWN_LABELS = 2

const WIDE = ['email', 'company']
const ROOM = 1000
const WIDE_LEAST = 256
const LEAST = 144

export const COLUMNS = ['email', 'phone', 'company', 'labels', 'city', 'birthday']

export const shownColumns = (chosen: string[]): string[] => chosen.filter((key) => COLUMNS.includes(key) && key !== 'labels')

const labels = (names: string[]): Mark[] => [
  ...names.slice(0, SHOWN_LABELS).map((name): Mark => ({ kind: 'tag', label: short(name, 100) })),
  ...(names.length > SHOWN_LABELS ? [{ kind: 'text' as const, text: `+${names.length - SHOWN_LABELS}`, tone: 'muted' as const }] : []),
]

const linked = (value: string, path: (value: string) => string): Line['cells'][number] => (value === '' ? '' : [{ kind: 'text', text: short(value, 200), to: link(path(value)) }])

const CELLS: Record<string, (t: Texts, row: Row) => Line['cells'][number]> = {
  email: (_, row) => linked(row.email, mailPath),
  phone: (_, row) => linked(row.phone, phonePath),
  company: (_, row) => short(work(row)),
  city: (_, row) => short(row.city),
  birthday: (t, row) => (row.birthday === '' ? '' : shownDay(t, row.birthday)),
}

export const shownName = (t: Texts, row: { name: string; company: string; email: string; phone: string }): string => row.name || row.company || row.email || row.phone || t('nameless')

export function columnsOf(t: Texts, chosen: string[]): Column[] {
  const name: Column = { key: 'name', title: t('column.name'), grow: true, sortable: true }
  const shown = shownColumns(chosen)
  const spare = Math.floor((ROOM - WIDE_LEAST - shown.length * LEAST) / (WIDE_LEAST - LEAST))
  const wide = shown.filter((key) => WIDE.includes(key)).slice(0, Math.max(0, spare))
  return [name, ...shown.map((key): Column => ({ key, title: t(`column.${key}`), hideOnNarrow: true, grow: wide.includes(key) }))]
}

export function lineOf(t: Texts, row: Row, chosen: string[], canWrite: boolean): Line {
  const name = short(shownName(t, row), 200)
  return {
    id: String(row.id),
    to: `/c/${row.id}`,
    cells: [[face(row.id, row.photo, name), { kind: 'text', text: name }, ...(chosen.includes('labels') ? labels(row.labels) : [])], ...shownColumns(chosen).map((key) => CELLS[key]?.(t, row) ?? '')],
    actions: canWrite
      ? [
          { id: 'star', icon: 'star', label: t(row.starred ? 'unstar' : 'star'), pressed: row.starred },
          { id: 'edit', icon: 'edit', label: t('edit') },
          { id: 'delete', icon: 'trash', label: t('delete'), danger: true },
        ]
      : undefined,
  }
}

export function pageOf(page: number, total: number) {
  const from = page * PER_PAGE + 1
  return total > PER_PAGE ? { from, to: Math.min(from + PER_PAGE - 1, total), total } : undefined
}
