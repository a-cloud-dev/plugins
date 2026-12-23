import { Button, Callout, Empty, List, ListItem, MultiSelectField, Row, Section, Spacer, Stack, Text, Timeline, ToggleChip, useRemember, useState } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get, post } from './generated.ts'
import { dayOf, shortDate, usePlural, useText } from './model.ts'
import { Panel } from './panel.tsx'
import { planLines, shiftedProject, tried, type Shift } from './plan-lines.ts'
import { ZOOMS } from './roadmap.tsx'
import { TimelineNotes } from './timeline-notes.tsx'
import { Shell } from './shell.tsx'
import type { Frame, PanelData, PlanData, ProjectView, SprintLoad } from './types.ts'

const rounded = (value: number) => Math.round(value * 10) / 10

function Capacity({ sprints, projects }: { sprints: SprintLoad[]; projects: ProjectView[] }) {
  const t = useText()
  const plural = usePlural()
  const visit = useTurn()
  if (sprints.length === 0) return null
  const words = (sprint: SprintLoad) => {
    const room = sprint.capacity ?? sprint.usual
    const load = room === null ? t('prj.backlog.points', { points: rounded(sprint.points) }) : t('prj.backlog.ofCapacity', { points: rounded(sprint.points), capacity: rounded(room) })
    const over = room === null ? 0 : rounded(sprint.points - room)
    return [load, over > 0 ? plural('prj.plan.over', over) : '', sprint.unsizedIssues > 0 ? t('prj.plan.unsized', { n: sprint.unsizedIssues }) : ''].filter(Boolean).join(' · ')
  }
  const dates = (sprint: SprintLoad) => (sprint.startsAt && sprint.endsAt ? `${shortDate(dayOf(sprint.startsAt), t)} – ${shortDate(dayOf(sprint.endsAt), t)}` : t('prj.plan.noDates'))
  return (
    <Section title={t('prj.plan.capacity')} hint={t('prj.plan.capacityHint')}>
      <List label={t('prj.plan.capacity')}>
        {sprints.map((sprint) => {
          const project = projects.find((entry) => entry.id === sprint.projectId)
          const room = sprint.capacity ?? sprint.usual
          const share = room === null || room === 0 ? 0 : Math.min(sprint.points / room, 1)
          return <ListItem key={sprint.id} title={sprint.name} description={[project?.name ?? '', dates(sprint)].join(' · ')} meta={words(sprint)} trailing={room === null ? [] : [{ kind: 'progress', value: share, label: words(sprint) }]} onPress={() => void visit('get', get(`/${project?.key ?? ''}/backlog`))} />
        })}
      </List>
    </Section>
  )
}

function Loads({ people }: Pick<PlanData, 'people'>) {
  const t = useText()
  const plural = usePlural()
  if (people.length === 0) return null
  return (
    <Section title={t('prj.plan.people')} hint={t('prj.plan.peopleHint')}>
      <List label={t('prj.plan.people')}>
        {people.map((person) => (
          <ListItem key={person.id} title={person.name || t('prj.deletedUser')} leading={[{ kind: 'avatar', name: person.name }]} meta={[t('prj.backlog.points', { points: rounded(person.points) }), plural('prj.plan.issues', person.issues), person.late > 0 ? t('prj.plan.late', { n: person.late }) : ''].filter(Boolean).join(' · ')} />
        ))}
      </List>
    </Section>
  )
}

type PlansProps = { frame: Frame; plan: PlanData; asked: string; panel?: PanelData | null }

export function Plans({ frame, plan, asked, panel }: PlansProps) {
  const t = useText()
  const plural = usePlural()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [zoom, setZoom] = useRemember('month', 'roadmap.zoom')
  const [open, setOpen] = useRemember(true, 'plan.open')
  const [trying, setTrying] = useRemember(false, 'plan.trying')
  const [shifts, setShifts] = useRemember<Shift[]>([], 'plan.shifts')
  const projects = frame.projects.filter((project) => plan.projects.includes(project.id))
  const base = asked === '' ? '/plan' : `/plan?projects=${asked}`
  const beside = (key: string) => `${base}${asked === '' ? '?' : '&'}issue=${key}`
  const back = panel ? beside(panel.detail.issue.key) : base
  const roadmap = tried(plan.roadmap, shifts)
  const { rows, links, overlaps, undated } = planLines({ roadmap, projects, sprints: plan.sprints, openOnly: open })
  const keyOf = (id: string) => [...roadmap.epics, ...roadmap.children].find((issue) => String(issue.id) === id)?.key ?? ''
  const choose = (keys: string[]) => void visit('get', get(keys.length === 0 ? '/plan' : `/plan?projects=${keys.join(',')}` as '/plan'))
  const openRow = (id: string) => {
    const project = projects.find((entry) => `p${entry.id}` === id)
    void visit('get', project ? get(`/${project.key}/roadmap`) : get(beside(keyOf(id)) as '/plan'))
  }
  const move = (shift: { id: string; start: string; end: string }) => {
    const line = rows.find((row) => row.id === shift.id)
    const project = shift.id.startsWith('p') ? Number(shift.id.slice(1)) : null
    const next = project === null ? [{ id: Number(shift.id), start: shift.start, end: shift.end }] : shiftedProject(roadmap, project, line ?? {}, shift)
    if (next.length === 0) return
    if (trying) setShifts([...shifts.filter((entry) => !next.some((change) => change.id === entry.id)), ...next])
    else void act('post', post('/plan'), { shifts: next, back })
  }
  const link = ({ from, to }: { from: string; to: string }) => {
    if (keyOf(from) !== '' && keyOf(to) !== '') void act('post', post(`/issues/${from}/links`), { issue: keyOf(to), kind: 'blocks', back })
  }
  const apply = async () => {
    if (await act('post', post('/plan'), { shifts, back })) setShifts([])
  }
  const several = projects.length > 1
  const markers = roadmap.milestones.map(({ date, name, projectId }) => ({ date, label: several ? `${projects.find((project) => project.id === projectId)?.key ?? ''} ${name}` : name }))
  return (
    <Shell frame={frame} title={t('prj.nav.plan')} active="plan" back={back} creating={creating} onCreating={setCreating}>
      <Stack gap={4}>
        <Row gap={2} wrap>
          {ZOOMS.map((id) => <ToggleChip key={id} label={t(`prj.roadmap.zoom.${id}`)} pressed={zoom === id} onChange={() => setZoom(id)} />)}
          <ToggleChip label={t('prj.roadmap.open')} pressed={open} onChange={setOpen} />
          <ToggleChip label={t('prj.plan.try')} pressed={trying} onChange={setTrying} />
          <Spacer />
          <MultiSelectField label={t('prj.nav.projects')} values={projects.map((project) => project.key)} options={frame.projects.filter((project) => !project.archived).map((project) => ({ value: project.key, label: project.name }))} onChange={choose} />
        </Row>
        {trying || shifts.length > 0 ? (
          <Row gap={2} wrap>
            <Text tone="muted">{shifts.length === 0 ? t('prj.plan.tryHint') : plural('prj.plan.tried', shifts.length)}</Text>
            {shifts.length === 0 ? null : <Button variant="filled" onPress={() => void apply()}>{t('prj.plan.apply')}</Button>}
            {shifts.length === 0 ? null : <Button variant="outlined" onPress={() => setShifts([])}>{t('prj.plan.discard')}</Button>}
          </Row>
        ) : null}
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        {roadmap.epics.length === 0 ? <Empty icon="bolt" title={t('prj.roadmap.empty')} body={t('prj.plan.emptyBody')} /> : <Timeline label={t('prj.nav.plan')} column={t('prj.report.col.issues')} scale={ZOOMS.find((id) => id === zoom) ?? 'month'} rows={rows} links={links} markers={markers} empty={t('prj.roadmap.allDone')} onOpen={openRow} onMove={move} onLink={link} />}
        <TimelineNotes overlaps={overlaps} undated={undated} onOpen={(key) => void visit('get', get(beside(key) as '/plan'))} />
        <Capacity sprints={plan.sprints} projects={projects} />
        <Loads people={plan.people} />
      </Stack>
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={base} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
