import { Button, Callout, Row, SearchField, Spacer, Stack, Text, ToggleChip, useNarrow, useRemember, useState } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { Agenda } from './calendar-agenda.tsx'
import { monthBeside, type Dated } from './calendar-days.ts'
import { Month } from './calendar-month.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { Cursor } from './cursor.tsx'
import { patch } from './generated.ts'
import { ROLE, useText } from './model.ts'
import { Panel } from './panel.tsx'
import { planAddress, PlanHead } from './plan-head.tsx'
import { Shell } from './shell.tsx'
import type { CalendarData, Config, Frame, IssueRow, PanelData, ProjectView, SavedPlan } from './types.ts'

const MONDAY = 1

function named(calendar: CalendarData, projects: ProjectView[]): CalendarData {
  const keyOf = (id: number | undefined) => projects.find((project) => project.id === id)?.key ?? ''
  const withKey = <Entry extends { name: string; projectId?: number }>(entry: Entry): Entry => (entry.name.startsWith(keyOf(entry.projectId)) ? entry : { ...entry, name: `${keyOf(entry.projectId)} ${entry.name}` })
  return projects.length < 2 ? calendar : { ...calendar, sprints: calendar.sprints.map(withKey), releases: calendar.releases.map(withKey) }
}

type PlanCalendarProps = { frame: Frame; projects: number[]; asked: string; plans: SavedPlan[]; config: Pick<Config, 'types' | 'statuses'>; calendar: CalendarData; panel?: PanelData | null }

export function PlanCalendar({ frame, projects, asked, plans, config, calendar, panel }: PlanCalendarProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [text, setText] = useState('')
  const [epics, setEpics] = useRemember(false, 'plan.calendar.epics')
  const { day } = calendar
  const held = frame.projects.filter((project) => projects.includes(project.id))
  const shown = named(calendar, held)
  const address = (issue: string) => planAddress('calendar', asked, { day, issue })
  const selected = panel?.detail.issue.key
  const back = address(selected ?? '')
  const words = text.trim().toLowerCase()
  const high = new Set(config.types.filter((type) => type.level === 0).map((type) => type.id))
  const issues = calendar.issues.filter((issue) => (epics || !high.has(issue.typeId)) && `${issue.key} ${issue.summary} ${issue.assigneeName ?? ''}`.toLowerCase().includes(words))
  const mayMove = (issue: IssueRow) => held.some((project) => project.id === issue.projectId && project.role >= ROLE.member && !project.archived)
  const go = (next: string) => void visit('get', planAddress('calendar', asked, { day: next }))
  const open = (key: string) => void visit('get', address(key))
  const move = (issue: IssueRow, dates: Dated) => void act('patch', patch(`/issues/${issue.id}`), { patch: dates, back })
  const title = new Intl.DateTimeFormat(t('prj.locale'), { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(new Date(`${day}T00:00:00Z`))
  return (
    <Shell frame={frame} title={t('prj.nav.plan')} active="plan" back={back} creating={creating} onCreating={setCreating}>
      <PlanHead active="calendar" asked={asked} plans={plans} projects={held} all={frame.projects} />
      <Stack gap={3}>
        <Row gap={2} wrap>
          <Button variant="outlined" onPress={() => go(monthBeside(day, -1))}>{t('prj.time.before')}</Button>
          <Text>{title}</Text>
          <Button variant="outlined" onPress={() => go(monthBeside(day, 1))}>{t('prj.time.after')}</Button>
          <Button variant="outlined" onPress={() => go('')}>{t('prj.report.today')}</Button>
          <Spacer />
          <ToggleChip label={t('prj.plan.epics')} pressed={epics} onChange={setEpics} />
          <SearchField label={t('prj.filter.text')} placeholder={t('prj.filter.text')} value={text} onChange={setText} />
        </Row>
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        {calendar.cut ? <Text tone="muted">{t('prj.plan.cut', { n: calendar.issues.length })}</Text> : null}
        {isNarrow ? <Agenda calendar={shown} config={config} issues={issues} open={address} /> : <Month calendar={shown} config={config} issues={issues} starts={MONDAY} selected={selected} canEdit={held.some((project) => project.role >= ROLE.member)} mayMove={mayMove} onOpen={open} onMove={move} onDate={go} />}
      </Stack>
      <Cursor keys={issues.map((issue) => issue.key)} selected={selected} onOpen={open} />
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={address('')} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
