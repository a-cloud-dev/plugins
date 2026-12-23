import { Board, Button, Callout, DateField, Empty, List, ListItem, Row, Section, Select, Spacer, Stack, ToggleChip, useRemember, useState, useT, type Mark } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { Cursor } from './cursor.tsx'
import { get, patch } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { ROLE, typeMark, useText } from './model.ts'
import { Panel } from './panel.tsx'
import { moved, NO_DATE, periodOf, periodsFor, span, ZOOMS, type Zoom } from './roadmap-model.ts'
import { Shell } from './shell.tsx'
import type { Config, Frame, IssueRow, PanelData, ProjectView, RoadmapData } from './types.ts'

type ProjectRoadmapProps = { frame: Frame; project: ProjectView; config: Config; roadmap: RoadmapData; panel?: PanelData | null }

type Dates = { startDate: string | null; dueDate: string | null }

type EpicsProps = { epics: IssueRow[]; config: Config; shareOf: (id: number) => { done: number; total: number }; selected?: string; canEdit: boolean; onOpen: (key: string) => void; onDates: (epic: IssueRow, dates: Dates) => void }

function EpicRow({ epic, config, shareOf, selected, canEdit, onOpen, onDates }: Omit<EpicsProps, 'epics'> & { epic: IssueRow }) {
  const t = useText()
  const { done, total } = shareOf(epic.id)
  const progress = t('prj.release.progress', { done, total })
  return (
    <Row gap={3} wrap>
      <List label={epic.key}>
        <ListItem
          title={epic.summary}
          struck={epic.resolved}
          selected={selected === epic.key}
          leading={[typeMark(config.types.find((type) => type.id === epic.typeId)), { kind: 'text', text: epic.key, tone: 'muted' }]}
          trailing={[{ kind: 'text', text: progress, tone: 'muted' }, { kind: 'progress', value: total === 0 ? 0 : done / total, label: progress }]}
          onPress={() => onOpen(epic.key)}
        />
      </List>
      <DateField label={t('prj.field.startDate')} value={epic.startDate ?? ''} disabled={!canEdit} onChange={(value) => onDates(epic, { startDate: value || null, dueDate: epic.dueDate })} />
      <DateField label={t('prj.field.dueDate')} value={epic.dueDate ?? ''} min={epic.startDate ?? undefined} disabled={!canEdit} onChange={(value) => onDates(epic, { startDate: epic.startDate, dueDate: value || null })} />
    </Row>
  )
}

function Timeline({ epics, config, zoom, shareOf, selected, canEdit, onOpen, onDates }: EpicsProps & { zoom: Zoom }) {
  const t = useText()
  const locale = useT()('prj.locale')
  const periods = periodsFor(zoom, epics, locale)
  const cards = epics.map((epic) => {
    const { done, total } = shareOf(epic.id)
    const marks: Mark[] = total === 0 ? [] : [{ kind: 'progress', value: done / total, label: t('prj.release.progress', { done, total }) }]
    return {
      id: String(epic.id),
      column: periodOf(epic, periods),
      title: epic.summary,
      meta: span(epic, t),
      struck: epic.resolved,
      leading: [typeMark(config.types.find((type) => type.id === epic.typeId)), { kind: 'text', text: epic.key, tone: 'muted' } as const],
      marks,
    }
  })
  const move = (card: string, column: string) => {
    const epic = epics.find((entry) => String(entry.id) === card)
    const dates = epic && column !== periodOf(epic, periods) ? moved(epic, column, periods) : null
    if (epic && dates && canEdit) onDates(epic, dates)
  }
  return (
    <Board
      label={t('prj.tab.roadmap')}
      columns={[{ id: NO_DATE, title: t('prj.roadmap.unscheduled') }, ...periods.map(({ id, title, isNow }) => ({ id, title, ...(isNow && { signal: 'blue' as const }) }))]}
      cards={cards}
      selected={epics.find((epic) => epic.key === selected)?.id.toString()}
      onOpen={(id) => { const epic = epics.find((entry) => String(entry.id) === id); if (epic) onOpen(epic.key) }}
      onMove={({ card, column }) => move(card, column)}
    />
  )
}

export function ProjectRoadmap({ frame, project, config, roadmap, panel }: ProjectRoadmapProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [zoom, setZoom] = useRemember('month', 'roadmap.zoom')
  const [layout, setLayout] = useRemember('timeline', 'roadmap.layout')
  const [open, setOpen] = useState(false)
  const base = `/${project.key}/roadmap`
  const selected = panel?.detail.issue.key
  const back = selected ? `${base}?issue=${selected}` : base
  const canEdit = project.role >= ROLE.member && !project.archived
  const epics = open ? roadmap.epics.filter((epic) => !epic.resolved) : roadmap.epics
  const show = (key: string) => void visit('get', get(`${base}?issue=${key}` as `/${string}/roadmap`))
  const shareOf = (id: number) => roadmap.progress.find((entry) => entry.epicId === id) ?? { done: 0, total: 0 }
  const setDates = (epic: IssueRow, dates: Dates) => void act('patch', patch(`/issues/${epic.id}`), { patch: dates, back })
  const shared = { epics, config, shareOf, selected, canEdit, onOpen: show, onDates: setDates }
  const createEpic = () => setCreating({ childLevel: 0 })
  return (
    <Shell frame={frame} title={project.name} active="roadmap" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="roadmap" back={back} />
      <Stack gap={3}>
        <Row gap={2} wrap>
          <Select compact label={t('prj.roadmap.layout')} value={layout} options={['timeline', 'dates'].map((id) => ({ value: id, label: t(`prj.roadmap.${id}`) }))} onChange={setLayout} />
          {layout === 'timeline' ? ZOOMS.map((id) => <ToggleChip key={id} label={t(`prj.roadmap.zoom.${id}`)} pressed={zoom === id} onChange={() => setZoom(id)} />) : null}
          <ToggleChip label={t('prj.roadmap.open')} pressed={open} onChange={setOpen} />
          <Spacer />
          {canEdit ? <Button variant="filled" onPress={createEpic}>{t('prj.roadmap.create')}</Button> : null}
        </Row>
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        {roadmap.epics.length === 0 ? <Empty icon="bolt" title={t('prj.roadmap.empty')} body={t('prj.roadmap.emptyBody')} /> : null}
        {epics.length > 0 && layout === 'timeline' ? <Timeline {...shared} zoom={zoom as Zoom} /> : null}
        {epics.length > 0 && layout === 'dates' ? (
          <Section title={t('prj.roadmap.dates')}>
            {epics.map((epic) => <EpicRow key={epic.id} {...shared} epic={epic} />)}
          </Section>
        ) : null}
      </Stack>
      <Cursor keys={epics.map((epic) => epic.key)} selected={selected} onOpen={show} />
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={base} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
