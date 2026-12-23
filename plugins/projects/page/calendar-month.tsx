import { Calendar, type ComponentProps } from '@a-cloud/ui'
import { afterChange, type Dated } from './calendar-days.ts'
import { addDays, dayOf, statusSignal, useText } from './model.ts'
import type { CalendarData, Config, IssueRow } from './types.ts'

type Shown = ComponentProps<'Calendar'>['entries'][number]

const SUNDAY = 7

type MonthProps = {
  calendar: CalendarData
  config: Pick<Config, 'types' | 'statuses'>
  issues: IssueRow[]
  starts: number
  selected?: string | undefined
  canEdit: boolean
  mayMove?: (issue: IssueRow) => boolean
  children?: ComponentProps<'Calendar'>['children']
  onOpen: (key: string) => void
  onMove: (issue: IssueRow, dates: Dated) => void
  onAdd?: (dates: Dated) => void
  onClose?: () => void
  onDate: (day: string) => void
  onDay?: (day: string) => void
}

export function useEntries({ calendar, config, issues, canEdit, mayMove }: Pick<MonthProps, 'calendar' | 'config' | 'issues' | 'canEdit' | 'mayMove'>): Shown[] {
  const t = useText()
  const today = dayOf(Date.now() / 1000)
  const span = (from: string, until: string) => ({ start: from < until ? from : until, end: addDays(from < until ? until : from, 1), allDay: true })
  const issueEntry = (issue: IssueRow): Shown => {
    const status = config.statuses.find((entry) => entry.id === issue.statusId)
    const isLate = !issue.resolved && issue.dueDate !== null && issue.dueDate < today
    const [from, until] = [issue.startDate ?? issue.dueDate ?? today, issue.dueDate ?? issue.startDate ?? today]
    return {
      id: String(issue.id),
      title: `${issue.key} ${issue.summary}`.slice(0, 500),
      ...span(from, until),
      signal: isLate ? 'red' : statusSignal(status, config.statuses),
      declined: issue.resolved,
      editable: canEdit && (mayMove?.(issue) ?? true),
      detail: [isLate ? t('prj.calendar.late') : status?.name, issue.assigneeName ?? t('prj.unassigned')].join(' · '),
    }
  }
  const sprints = calendar.sprints.map((sprint): Shown => ({ id: `sprint-${sprint.id}`, title: sprint.name, ...span(dayOf(sprint.startsAt ?? 0), dayOf(sprint.endsAt ?? 0)), signal: 'gray', state: 'free', editable: false, detail: t('prj.field.sprint') }))
  const releases = calendar.releases.map((release): Shown => ({ id: `release-${release.id}`, title: `${t('prj.calendar.release')} ${release.name}`, ...span(release.date, release.date), signal: release.released ? 'green' : 'violet', state: 'free', editable: false }))
  return [...sprints, ...releases, ...issues.map(issueEntry)]
}

export function Month({ calendar, config, issues, starts, selected, canEdit, mayMove, children, onOpen, onMove, onAdd, onClose, onDate, onDay }: MonthProps) {
  const t = useText()
  const entries = useEntries({ calendar, config, issues, canEdit, ...(mayMove ? { mayMove } : {}) })
  const find = (id: string) => issues.find((issue) => String(issue.id) === id)
  const current = issues.find((issue) => issue.key === selected)
  return (
    <Calendar
      label={t('prj.tab.calendar')}
      view="month"
      date={calendar.day}
      entries={entries}
      weekStart={starts === 0 ? SUNDAY : starts}
      selected={current ? String(current.id) : undefined}
      onOpen={(id) => { const issue = find(id); if (issue) onOpen(issue.key) }}
      onChange={canEdit ? ({ id, start, end, kind, copy }) => { const issue = find(id); if (issue && !copy) onMove(issue, afterChange(issue, start, end, kind)) } : undefined}
      onCreate={canEdit && onAdd ? ({ start, end }) => onAdd(afterChange({ startDate: null, dueDate: null }, start, end, 'resize')) : undefined}
      onClose={onClose}
      onDate={onDate}
      onDay={onDay}
    >
      {children}
    </Calendar>
  )
}
