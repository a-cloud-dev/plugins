import { Button, Callout, Menu, Row, SearchField, Select, Spacer, Stack, Text, ToggleChip, useRemember, useState } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { optionsOf, quickly } from './board-choice.ts'
import { BoardFilter, useChoice } from './board-filter.tsx'
import { Agenda } from './calendar-agenda.tsx'
import { monthBeside, weekOf, type Dated } from './calendar-days.ts'
import { Month } from './calendar-month.tsx'
import { Week } from './calendar-week.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { Cursor } from './cursor.tsx'
import { get, patch } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { addDays, dateOf, dayOf, ROLE, shortDate, useText, weekday } from './model.ts'
import { Panel } from './panel.tsx'
import { QuickLine } from './quick-line.tsx'
import { isPhone } from './screen.ts'
import { Shell } from './shell.tsx'
import type { CalendarData, Config, Frame, IssueRow, PanelData, ProjectView } from './types.ts'

const VIEWS = ['month', 'week'] as const
const STARTS = [1, 0, 6] as const
const TODAY = 'today'
const SUNDAY = '2026-03-01'

type Asked = { view?: string; day?: string; issue?: string }

function calendarAddress(project: string, { view, day, issue }: Asked) {
  const parts = [view === 'week' ? 'view=week' : '', day ? `day=${day}` : '', issue ? `issue=${issue}` : ''].filter(Boolean)
  return get(`/${project}/calendar${parts.length === 0 ? '' : '?'}${parts.join('&')}` as `/${string}/calendar`)
}

function titleOf(calendar: CalendarData, days: string[], t: ReturnType<typeof useText>): string {
  if (calendar.view === 'week') return `${shortDate(days[0]!, t)} – ${dateOf(days[6]!, t)}`
  return new Intl.DateTimeFormat(t('prj.locale'), { month: 'long', year: 'numeric', timeZone: 'UTC' }).format(new Date(`${calendar.day}T00:00:00Z`))
}

function namedDays({ startDate, dueDate }: Dated, t: ReturnType<typeof useText>): string {
  if (dueDate === null) return t('prj.calendar.undated')
  return startDate === null ? weekday(dueDate, t) : `${shortDate(startDate, t)} – ${shortDate(dueDate, t)}`
}

function Around({ calendar, days }: { calendar: CalendarData; days: string[] }) {
  const t = useText()
  const [first, last] = [days[0]!, days[6]!]
  const sprints = calendar.sprints.filter((sprint) => dayOf(sprint.startsAt ?? 0) <= last && dayOf(sprint.endsAt ?? 0) >= first)
  const releases = calendar.releases.filter(({ date }) => date >= first && date <= last)
  const told = [...sprints.map((sprint) => `${sprint.name}: ${shortDate(dayOf(sprint.startsAt ?? 0), t)} – ${shortDate(dayOf(sprint.endsAt ?? 0), t)}`), ...releases.map((release) => `${t('prj.calendar.release')} ${release.name}: ${shortDate(release.date, t)}`)]
  return told.length === 0 ? null : <Text tone="muted">{told.join(' · ')}</Text>
}

type ProjectCalendarProps = { frame: Frame; project: ProjectView; config: Config; calendar: CalendarData; panel?: PanelData | null }

export function ProjectCalendar({ frame, project, config, calendar, panel }: ProjectCalendarProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [adding, setAdding] = useState<Dated | null>(null)
  const [text, setText] = useState('')
  const [starts, setStarts] = useRemember<number>(1, 'calendar.starts')
  const [waits, setWaits] = useRemember(false, 'calendar.undated')
  const { choice, keep } = useChoice(`${project.key}:calendar`, '')
  const { view, day } = calendar
  const asked = { view, day }
  const base = calendarAddress(project.key, asked)
  const selected = panel?.detail.issue.key
  const back = calendarAddress(project.key, { ...asked, issue: selected ?? '' })
  const canEdit = project.role >= ROLE.member && !project.archived
  const go = (next: Asked) => void visit('get', calendarAddress(project.key, { ...asked, ...next }))
  const open = (issue: string) => calendarAddress(project.key, { ...asked, issue })
  const issues = quickly(calendar.issues, config.types, text, choice)
  const undated = quickly(calendar.undated, config.types, text, choice)
  const days = weekOf(day, starts)
  const step = (by: number) => go({ day: view === 'week' ? addDays(day, by * 7) : monthBeside(day, by) })
  const small = isPhone()
  const wait = (on: boolean) => {
    setWaits(on)
    if (view === 'month') go({ view: 'week' })
  }
  const dayName = (at: number) => new Intl.DateTimeFormat(t('prj.locale'), { weekday: 'long', timeZone: 'UTC' }).format(new Date(`${addDays(SUNDAY, at)}T00:00:00Z`))
  const move = (issue: IssueRow, dates: Dated) => void act('patch', patch(`/issues/${issue.id}`), { patch: dates, back })
  const line = adding ? <QuickLine key={adding.dueDate} project={project} config={config} where={namedDays(adding, t)} place={adding} back={back} onClose={() => setAdding(null)} /> : null
  return (
    <Shell frame={frame} title={project.name} active="calendar" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="calendar" back={back} />
      <Stack gap={3}>
        <Row gap={2} wrap>
          <Button variant="outlined" onPress={() => step(-1)}>{t('prj.time.before')}</Button>
          <Text>{titleOf(calendar, days, t)}</Text>
          <Button variant="outlined" onPress={() => step(1)}>{t('prj.time.after')}</Button>
          {small ? null : <Button variant="outlined" onPress={() => go({ day: '' })}>{t('prj.report.today')}</Button>}
          <Spacer />
          {calendar.undatedTotal > 0 ? <ToggleChip label={t('prj.calendar.waiting', { n: calendar.undatedTotal })} pressed={view === 'week' && waits} onChange={wait} /> : null}
          <Select compact label={t('prj.calendar.view')} value={view} options={VIEWS.map((value) => ({ value, label: t(`prj.calendar.${value}`) }))} onChange={(next) => go({ view: next })} />
          <Menu label={t('prj.more')} icon="more" items={[...(small ? [{ id: TODAY, label: t('prj.report.today') }] : []), ...STARTS.map((at) => ({ id: String(at), label: t('prj.calendar.starts', { day: dayName(at) }), ...(at === starts ? { icon: 'check' as const } : {}) }))]} onChoose={(id) => (id === TODAY ? go({ day: '' }) : setStarts(Number(id)))} />
        </Row>
        <Row gap={2} wrap>
          {small ? null : <SearchField label={t('prj.filter.text')} placeholder={t('prj.filter.text')} value={text} onChange={setText} />}
          <BoardFilter options={optionsOf([...calendar.issues, ...calendar.undated], config.types)} choice={choice} me={frame.me} onChange={keep} />
        </Row>
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        {calendar.cut ? <Text tone="muted">{t('prj.calendar.cut', { n: calendar.issues.length })}</Text> : null}
        {view === 'week' ? line : null}
        {view === 'week' ? (
          <>
            <Around calendar={calendar} days={days} />
            <Week calendar={calendar} config={config} issues={issues} undated={undated} days={days} waits={waits} selected={selected} canEdit={canEdit} onOpen={(key) => void visit('get', open(key))} onMove={move} onAdd={(at) => setAdding({ startDate: null, dueDate: at })} />
          </>
        ) : small ? (
          <Agenda calendar={calendar} config={config} issues={issues} open={open} />
        ) : (
          <Month calendar={calendar} config={config} issues={issues} starts={starts} selected={selected} canEdit={canEdit} onOpen={(key) => void visit('get', open(key))} onMove={move} onAdd={setAdding} onClose={() => setAdding(null)} onDate={(at) => go({ day: at })} onDay={(at) => go({ view: 'week', day: at })}>
            {line}
          </Month>
        )}
      </Stack>
      <Cursor keys={issues.map((issue) => issue.key)} selected={selected} onOpen={(key) => void visit('get', open(key))} />
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={base} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
