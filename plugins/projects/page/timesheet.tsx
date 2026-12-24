import { Button, Callout, FileLink, Menu, Row, Select, Spacer, Stack, Table, Text, ToggleChip, useNarrow, useRemember, useState } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { DayLine } from './day-line.tsx'
import { get, post, put } from './generated.ts'
import { TimeDialog, type TimeEntry } from './issue-worklog.tsx'
import { addDays, dateOf, dayOf, minutesText, parseMinutes, shortDate, useText, weekday } from './model.ts'
import { Panel } from './panel.tsx'
import { Shell } from './shell.tsx'
import type { Frame, PanelData, SheetData } from './types.ts'

const EVERYONE = 'all'
const DAYS = 7
const WORKDAYS = 5
const LONGEST = 1440

function spanOf(from: string, t: ReturnType<typeof useText>): string {
  const until = addDays(from, DAYS - 1)
  const isThisYear = until.slice(0, 4) === dayOf(Date.now() / 1000).slice(0, 4)
  return t('prj.time.week', { from: shortDate(from, t), until: isThisYear ? shortDate(until, t) : dateOf(until, t) })
}

type Asked = { week?: string; person?: string; project?: string; issue?: string; export?: string }

export function sheetAddress(asked: Asked): '/timesheet' {
  const parts = Object.entries(asked).filter(([, value]) => value)
  return `/timesheet${parts.length === 0 ? '' : '?'}${parts.map(([name, value]) => `${name}=${encodeURIComponent(value ?? '')}`).join('&')}` as '/timesheet'
}

const total = (days: number[]) => days.reduce((sum, day) => sum + day, 0)
const cell = (minutes: number) => (minutes === 0 ? '' : minutesText(minutes))

type TimesheetProps = { frame: Frame; sheet: SheetData; exported: boolean; panel?: PanelData | null }

export function Timesheet({ frame, sheet, exported, panel }: TimesheetProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [typing, setTyping] = useState('')
  const [isWrong, setWrong] = useState(false)
  const [weekend, setWeekend] = useRemember(false, 'weekend')
  const [logging, setLogging] = useState<string | null>(null)
  const person = sheet.everyone ? EVERYONE : sheet.person === frame.me ? '' : sheet.person
  const asked = { week: sheet.from, person, project: sheet.project }
  const go = (next: Asked) => void visit('get', sheetAddress({ ...asked, ...next }))
  const base = sheetAddress(asked)
  const back = panel ? sheetAddress({ ...asked, issue: panel.detail.issue.key }) : base
  const log = (entry: TimeEntry, issue: string) => act('post', post('/timesheet'), { issue, entry, back })
  const dates = Array.from({ length: DAYS }, (_, day) => addDays(sheet.from, day))
  const shown = dates.map((_, day) => day).filter((day) => day < WORKDAYS || weekend || (sheet.days[day] ?? 0) > 0)
  const isMine = person === ''
  const mayType = isMine && !isNarrow
  const picked = sheet.lines.find((line) => line.key !== '' && line.key === typing)
  const isNow = dates.includes(dayOf(Date.now() / 1000))
  const people = [
    { value: '', label: t('prj.time.mine') },
    { value: EVERYONE, label: t('prj.time.everyone') },
    ...(person === '' || sheet.everyone ? [] : [{ value: person, label: sheet.name || t('prj.deletedUser') }]),
  ]
  const isWide = shown.length > WORKDAYS
  const byDay = (days: number[]) => {
    const parts = shown.flatMap((day) => (days[day] ? [`${weekday(dates[day] ?? '', t)}: ${minutesText(days[day])}`] : []))
    return (parts.length > 1 ? [minutesText(total(days)), ...parts] : parts).join(' · ')
  }
  const below = (days: number[]) => (isNarrow ? byDay(days) : isWide && total(days) > 0 ? minutesText(total(days)) : '')
  const isSummed = !isNarrow && !isWide
  const named = (text: string, days: number[]) => (below(days) === '' ? text : { text, below: below(days) })
  const atEnd = (sum: number) => (isSummed ? [cell(sum)] : [])
  const lines = sheet.lines.map((line) => ({ id: line.key || line.id, cells: [named(line.key === '' ? line.title || t('prj.deletedUser') : `${line.key}  ${line.title}`.slice(0, 500), line.days), ...shown.map((day) => (mayType ? { text: cell(line.days[day] ?? 0), edit: true as const } : cell(line.days[day] ?? 0))), ...atEnd(total(line.days))], ...(line.key === '' ? {} : { actions: [{ id: 'open', icon: 'open' as const, label: `${t('prj.issue.open')}: ${line.key}` }] }) }))
  const sums = { id: 'sum', cells: [named(t('prj.time.total'), sheet.days), ...shown.map((day) => cell(sheet.days[day] ?? 0)), ...atEnd(total(sheet.days))] }
  const open = (id: string) => {
    if (id === 'sum') return
    if (isMine && isNarrow) return setTyping(id)
    go(sheet.everyone ? { person: id === frame.me ? '' : id } : { issue: id })
  }
  const type = ({ row, column, text }: { row: string; column: string; text: string }) => {
    const line = sheet.lines.find((entry) => entry.key === row)
    const minutes = parseMinutes(text) ?? (text.trim() === '' ? 0 : LONGEST + 1)
    setWrong(minutes > LONGEST)
    if (line && minutes <= LONGEST && minutes !== line.days[dates.indexOf(column)]) void act('put', put('/timesheet'), { issue: row, entry: { minutes, workedOn: column, note: '' }, back })
  }
  return (
    <Shell frame={frame} title={t('prj.nav.time')} active="time" back={back} creating={creating} onCreating={setCreating}>
      <Stack gap={4}>
        <Row gap={2} wrap>
          <Button variant="outlined" onPress={() => go({ week: addDays(sheet.from, -DAYS) })}>{t('prj.time.before')}</Button>
          <Text>{spanOf(sheet.from, t)}</Text>
          <Button variant="outlined" onPress={() => go({ week: addDays(sheet.from, DAYS) })}>{t('prj.time.after')}</Button>
          {isNow ? null : <Button variant="outlined" onPress={() => go({ week: '' })}>{t('prj.time.now')}</Button>}
          <Spacer />
          <ToggleChip label={t('prj.time.weekend')} pressed={weekend} onChange={setWeekend} />
          <Select compact label={t('prj.time.whose')} value={person} options={people} onChange={(next) => go({ person: next })} />
          <Select compact label={t('prj.field.project')} value={sheet.project} options={[{ value: '', label: t('prj.time.allProjects') }, ...frame.projects.map((project) => ({ value: project.key, label: project.name }))]} onChange={(project) => go({ project })} />
          <Button variant="filled" onPress={() => setLogging('')}>{t('prj.worklog.add')}</Button>
          <Menu label={t('prj.more')} icon="more" items={[{ id: 'export', icon: 'download', label: t('prj.export.action') }]} onChoose={() => go({ export: 'csv' })} />
        </Row>
        {exported ? (
          <Row gap={2}>
            <Text>{t('prj.export.ready')}</Text>
            <FileLink label="timesheet.csv" file="timesheet.csv" />
          </Row>
        ) : null}
        {error === '' || logging !== null ? null : <Callout tone="danger">{error}</Callout>}
        {isWrong ? <Callout tone="danger">{t('prj.time.wrong')}</Callout> : null}
        {picked ? (
          <DayLine
            key={picked.key + sheet.from}
            title={`${picked.key}  ${picked.title}`}
            days={shown.map((day) => ({ date: dates[day] ?? '', label: weekday(dates[day] ?? '', t), minutes: picked.days[day] ?? 0 }))}
            today={dayOf(Date.now() / 1000)}
            onLog={(workedOn, minutes) => log({ minutes, workedOn, note: '' }, picked.key)}
            onClose={() => setTyping('')}
          />
        ) : null}
        {isMine && isNarrow && lines.length > 0 && !picked ? <Text tone="muted">{t('prj.phone.tap')}</Text> : null}
        <Table
          label={t('prj.nav.time')}
          columns={[
            { key: 'title', title: t(sheet.everyone ? 'prj.time.person' : 'prj.time.issue'), grow: true },
            ...shown.map((day) => ({ key: dates[day] ?? '', title: weekday(dates[day] ?? '', t), hideOnNarrow: true, align: 'end' as const })),
            ...(!isSummed ? [] : [{ key: 'total', title: t('prj.time.total'), align: 'end' as const }]),
          ]}
          rows={lines.length === 0 ? [] : [...lines, sums]}
          empty={t('prj.time.empty')}
          onEdit={mayType ? type : undefined}
          onPress={open}
          onAction={({ row }) => go({ issue: row })}
        />
      </Stack>
      <TimeDialog key={logging} open={logging !== null} choosing={logging ?? ''} day={isNow ? undefined : sheet.from} error={error} onClose={() => setLogging(null)} onLog={log} />
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={base} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
