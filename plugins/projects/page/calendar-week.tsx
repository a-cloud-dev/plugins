import { type ComponentProps } from '@a-cloud/ui'
import { cardOf } from './board-model.ts'
import { dayIn, movedTo, type Dated } from './calendar-days.ts'
import { Board } from './fitting.tsx'
import { localDay, useText, weekday } from './model.ts'
import type { CalendarData, Config, IssueRow } from './types.ts'

const UNDATED = 'none'
const FIELDS = ['priority', 'points', 'parent']

type Move = Parameters<NonNullable<ComponentProps<'Board'>['onMove']>>[0]

type WeekProps = { calendar: CalendarData; config: Config; issues: IssueRow[]; undated: IssueRow[]; days: string[]; waits: boolean; selected?: string | undefined; canEdit: boolean; onOpen: (key: string) => void; onMove: (issue: IssueRow, dates: Dated) => void; onAdd: (day: string | null) => void }

export function Week({ calendar, config, issues, undated, days, waits, selected, canEdit, onOpen, onMove, onAdd }: WeekProps) {
  const t = useText()
  const today = localDay()
  const add = (where: string) => (canEdit ? { add: `${t('prj.issue.create')}: ${where}` } : {})
  const waiting = calendar.undatedTotal > calendar.undated.length ? t('prj.calendar.someUndated', { n: calendar.undated.length, all: calendar.undatedTotal }) : t('prj.calendar.undated')
  const columns = [...(waits ? [{ id: UNDATED, title: waiting, ...add(waiting) }] : []), ...days.map((day) => ({ id: day, title: weekday(day, t), ...(day === today ? { signal: 'blue' as const } : {}), ...add(weekday(day, t)) }))]
  const placed = [...issues.flatMap((issue) => {
    const column = dayIn(issue, days)
    return column === null ? [] : [{ issue, column }]
  }), ...(waits ? undated : []).map((issue) => ({ issue, column: UNDATED }))]
  const find = (card: string) => placed.find(({ issue }) => String(issue.id) === card)
  const move = ({ card, column }: Move) => {
    const held = find(card)
    if (held && held.column !== column) onMove(held.issue, movedTo(held.issue, held.column === UNDATED ? null : held.column, column === UNDATED ? null : column))
  }
  const current = placed.find(({ issue }) => issue.key === selected)
  return (
    <Board
      label={t('prj.tab.calendar')}
      columns={columns}
      cards={placed.map(({ issue, column }) => ({ ...cardOf({ types: config.types, t, fields: FIELDS }, issue), column }))}
      selected={current ? String(current.issue.id) : undefined}
      onOpen={(card) => { const held = find(card); if (held) onOpen(held.issue.key) }}
      onMove={canEdit ? move : undefined}
      onAdd={canEdit ? (column) => onAdd(column === UNDATED ? null : column) : undefined}
    />
  )
}
