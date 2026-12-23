import { List, ListItem, Section, Stack, Table, Text, type Mark } from '@a-cloud/ui'
import { layOut, monthOf, type Entry, type Slot } from './calendar-days.ts'
import { dateOf, dayOf, statusSignal, typeLook, useText, weekday } from './model.ts'
import { isPhone } from './screen.ts'
import type { CalendarData, Config, IssueRow, Sprint } from './types.ts'

const LINES = 5

type Release = CalendarData['releases'][number]
export type What = { kind: 'issue'; issue: IssueRow } | { kind: 'sprint'; sprint: Sprint } | { kind: 'release'; release: Release }

export function entriesOf(calendar: CalendarData, issues: IssueRow[]): Entry<What>[] {
  const sprints = calendar.sprints.map((sprint): Entry<What> => ({ from: dayOf(sprint.startsAt ?? 0), until: dayOf(sprint.endsAt ?? 0), what: { kind: 'sprint', sprint } }))
  const releases = calendar.releases.map((release): Entry<What> => ({ from: release.date, until: release.date, what: { kind: 'release', release } }))
  const dated = issues.map((issue): Entry<What> => ({ from: issue.startDate ?? issue.dueDate ?? '', until: issue.dueDate ?? issue.startDate ?? '', what: { kind: 'issue', issue } }))
  return [...sprints, ...releases, ...dated]
}

type MonthProps = { calendar: CalendarData; config: Config; issues: IssueRow[]; starts: number; open: (key: string) => string; week: (day: string) => string }

function useMarks({ config, open }: Pick<MonthProps, 'config' | 'open'>) {
  const t = useText()
  const today = dayOf(Date.now() / 1000)
  const lead = (what: What): Mark => {
    if (what.kind === 'sprint') return { kind: 'icon', icon: 'board', label: t('prj.field.sprint') }
    if (what.kind === 'release') return { kind: 'icon', icon: 'rocket', label: t('prj.calendar.release'), signal: what.release.released ? 'green' : 'violet' }
    const { issue } = what
    const status = config.statuses.find((entry) => entry.id === issue.statusId)
    const isLate = !issue.resolved && issue.dueDate !== null && issue.dueDate < today
    return { kind: 'icon', icon: typeLook(config.types.find((type) => type.id === issue.typeId)).icon, label: isLate ? t('prj.calendar.late') : (status?.name ?? ''), signal: isLate ? 'red' : statusSignal(status, config.statuses) }
  }
  const name = (what: What, short = false): Mark => {
    if (what.kind === 'sprint') return { kind: 'text', text: what.sprint.name, tone: 'muted' }
    if (what.kind === 'release') return { kind: 'text', text: what.release.name, tone: 'muted' }
    const { key, summary, resolved } = what.issue
    return { kind: 'text', text: short ? key : `${key} ${summary}`.slice(0, 200), struck: resolved, to: open(key) }
  }
  const cell = (slot: Slot<What>): string | Mark[] => {
    if (slot === null) return ''
    if (slot.part === 'middle') return [{ kind: 'text', text: '→', tone: 'subtle' }]
    if (slot.part === 'end') return [{ kind: 'text', text: '→', tone: 'subtle' }, name(slot.what, true)]
    return [lead(slot.what), name(slot.what)]
  }
  return { lead, cell }
}

function Agenda({ calendar, config, issues, starts, open }: MonthProps) {
  const t = useText()
  const { lead } = useMarks({ config, open })
  const month = calendar.day.slice(0, 7)
  const entries = entriesOf(calendar, issues)
  const days = monthOf(calendar.day, starts).flat().filter((day) => day.startsWith(month))
  const held = days.map((day) => ({ day, on: entries.filter((entry) => entry.until === day) })).filter(({ on }) => on.length > 0)
  const title = (what: What) => (what.kind === 'issue' ? what.issue.summary : what.kind === 'sprint' ? t('prj.calendar.ends', { name: what.sprint.name }) : what.release.name)
  return (
    <Stack gap={3}>
      {held.length === 0 ? <Text tone="muted">{t('prj.calendar.nothing')}</Text> : null}
      {held.map(({ day, on }) => (
        <Section key={day} title={weekday(day, t)}>
          <List label={dateOf(day, t)}>
            {on.map(({ what }, at) => <ListItem key={at} title={title(what)} leading={[lead(what)]} {...(what.kind === 'issue' ? { description: what.issue.key, struck: what.issue.resolved, to: open(what.issue.key) } : {})} />)}
          </List>
        </Section>
      ))}
    </Stack>
  )
}

export function Month(props: MonthProps) {
  const t = useText()
  const { calendar, issues, starts, week } = props
  const { cell } = useMarks(props)
  if (isPhone()) return <Agenda {...props} />
  const today = dayOf(Date.now() / 1000)
  const month = calendar.day.slice(0, 7)
  const weeks = monthOf(calendar.day, starts).map((days) => layOut(entriesOf(calendar, issues), days, LINES))
  const number = (day: string): Mark => {
    const label = String(Number(day.slice(8)))
    return day === today ? { kind: 'chip', label, signal: 'blue' } : { kind: 'text', text: label, ...(day.startsWith(month) ? {} : { tone: 'subtle' as const }) }
  }
  const rows = weeks.flatMap(({ days, lines, more }) => [
    { id: days[0]!, cells: days.map(number), to: week(days[0]!) },
    ...lines.map((line, at) => ({ id: `${days[0]}-${at}`, cells: line.map(cell) })),
    ...(more.some((count) => count > 0) ? [{ id: `${days[0]}-more`, cells: more.map((count, at): string | Mark => (count === 0 ? '' : { kind: 'text', text: t('prj.calendar.more', { n: count }), tone: 'muted', to: week(days[at]!) })) }] : []),
  ])
  const titles = weeks[0]!.days.map((day) => new Intl.DateTimeFormat(t('prj.locale'), { weekday: 'short', timeZone: 'UTC' }).format(new Date(`${day}T00:00:00Z`)))
  return <Table label={t('prj.tab.calendar')} columns={titles.map((title, at) => ({ key: `d${at}`, title }))} rows={rows} />
}
