import { Button, Callout, Empty, Row, Spacer, Stack, Timeline, ToggleChip, useRemember, useState } from '@a-cloud/ui'
import { BESIDE, useAct, useTurn } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { Cursor } from './cursor.tsx'
import { get, patch, post } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { ROLE, useText } from './model.ts'
import { Panel } from './panel.tsx'
import { linesOf } from './roadmap-lines.ts'
import { TimelineNotes } from './timeline-notes.tsx'
import { Shell } from './shell.tsx'
import type { Config, Frame, PanelData, ProjectView, RoadmapData } from './types.ts'

export const ZOOMS = ['week', 'month', 'quarter'] as const

type ProjectRoadmapProps = { frame: Frame; project: ProjectView; config: Config; roadmap: RoadmapData; panel?: PanelData | null }

export function ProjectRoadmap({ frame, project, config, roadmap, panel }: ProjectRoadmapProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [zoom, setZoom] = useRemember('month', 'roadmap.zoom')
  const [open, setOpen] = useState(false)
  const base = `/${project.key}/roadmap`
  const selected = panel?.detail.issue.key
  const back = selected ? `${base}?issue=${selected}` : base
  const canEdit = project.role >= ROLE.member && !project.archived
  const epics = open ? roadmap.epics.filter((epic) => !epic.resolved) : roadmap.epics
  const show = (key: string) => void visit('get', get(`${base}?issue=${key}` as `/${string}/roadmap`), undefined, BESIDE)
  const { rows, links, overlaps, undated } = linesOf(roadmap, epics, config.sprints, open)
  const all = [...roadmap.epics, ...roadmap.children]
  const keyOf = (id: string) => all.find((issue) => String(issue.id) === id)?.key ?? ''
  const move = ({ id, start, end }: { id: string; start: string; end: string }) => void act('patch', patch(`/issues/${id}`), { patch: { startDate: start, dueDate: end }, back })
  const link = ({ from, to }: { from: string; to: string }) => void act('post', post(`/issues/${from}/links`), { issue: keyOf(to), kind: 'blocks', back })
  const createEpic = () => setCreating({ childLevel: 0 })
  return (
    <Shell frame={frame} title={project.name} active="roadmap" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="roadmap" back={back} />
      <Stack gap={3}>
        <Row gap={2} wrap>
          {ZOOMS.map((id) => <ToggleChip key={id} label={t(`prj.roadmap.zoom.${id}`)} pressed={zoom === id} onChange={() => setZoom(id)} />)}
          <ToggleChip label={t('prj.roadmap.open')} pressed={open} onChange={setOpen} />
          <Spacer />
          {canEdit ? <Button variant="filled" onPress={createEpic}>{t('prj.roadmap.create')}</Button> : null}
        </Row>
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        {roadmap.epics.length === 0 ? <Empty icon="bolt" title={t('prj.roadmap.empty')} body={t('prj.roadmap.emptyBody')} /> : null}
        {roadmap.epics.length > 0 ? (
          <Timeline
            label={t('prj.tab.roadmap')}
            column={t('prj.report.col.issues')}
            scale={ZOOMS.find((id) => id === zoom) ?? 'month'}
            rows={rows}
            links={links}
            markers={roadmap.milestones.slice(0, 100).map(({ date, name }) => ({ date, label: name }))}
            empty={t('prj.roadmap.allDone')}
            onOpen={(id) => show(keyOf(id))}
            {...(canEdit ? { onMove: move, onLink: link } : {})}
          />
        ) : null}
        <TimelineNotes overlaps={overlaps} undated={undated} onOpen={show} />
      </Stack>
      <Cursor keys={epics.map((epic) => epic.key)} selected={selected} onOpen={show} />
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={base} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
