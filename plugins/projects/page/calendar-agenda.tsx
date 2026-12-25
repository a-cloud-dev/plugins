import { List, Section, Stack, Text, type Mark } from '@a-cloud/ui'
import { daysOf } from './calendar-days.ts'
import { ListItem } from './fitting.tsx'
import { dateOf, dayOf, localDay, statusSignal, typeLook, useText, weekday } from './model.ts'
import type { CalendarData, Config, IssueRow } from './types.ts'

type Line = { day: string; title: string; lead: Mark; issue?: IssueRow }

type AgendaProps = { calendar: CalendarData; config: Pick<Config, 'types' | 'statuses'>; issues: IssueRow[]; open: (key: string) => string }

function useLines({ calendar, config, issues }: AgendaProps): Line[] {
  const t = useText()
  const today = localDay()
  const ofIssue = (issue: IssueRow): Line => {
    const status = config.statuses.find((entry) => entry.id === issue.statusId)
    const isLate = !issue.resolved && issue.dueDate !== null && issue.dueDate < today
    const { icon } = typeLook(config.types.find((type) => type.id === issue.typeId))
    const lead: Mark = { kind: 'icon', icon, label: isLate ? t('prj.calendar.late') : (status?.name ?? ''), signal: isLate ? 'red' : statusSignal(status, config.statuses) }
    return { day: issue.dueDate ?? issue.startDate ?? '', title: issue.summary, lead, issue }
  }
  const sprints = calendar.sprints.map((sprint): Line => ({ day: dayOf(sprint.endsAt ?? 0), title: t('prj.calendar.ends', { name: sprint.name }), lead: { kind: 'icon', icon: 'board', label: t('prj.field.sprint') } }))
  const releases = calendar.releases.map((release): Line => ({ day: release.date, title: release.name, lead: { kind: 'icon', icon: 'rocket', label: t('prj.calendar.release'), signal: release.released ? 'green' : 'violet' } }))
  return [...sprints, ...releases, ...issues.map(ofIssue)]
}

export function Agenda(props: AgendaProps) {
  const t = useText()
  const lines = useLines(props)
  const held = daysOf(props.calendar.day).map((day) => ({ day, on: lines.filter((line) => line.day === day) })).filter(({ on }) => on.length > 0)
  return (
    <Stack gap={3}>
      {held.length === 0 ? <Text tone="muted">{t('prj.calendar.nothing')}</Text> : null}
      {held.map(({ day, on }) => (
        <Section key={day} title={weekday(day, t)}>
          <List label={dateOf(day, t)}>
            {on.map(({ title, lead, issue }, at) => <ListItem key={at} title={title} leading={[lead]} {...(issue ? { description: issue.key, struck: issue.resolved, to: props.open(issue.key) } : {})} />)}
          </List>
        </Section>
      ))}
    </Stack>
  )
}
