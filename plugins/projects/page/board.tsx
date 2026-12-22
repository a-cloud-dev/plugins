import { Board, Checkbox, Hotkey, Row, Select, Text, TextField, useRemember, useState, useVisit, type ComponentProps } from '@a-cloud/ui'
import { boardCards, boardColumns, boardLanes, moveOf, nextKey, quickly, type Group } from './board-model.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get, post } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { Panel } from './panel.tsx'
import { ROLE, useText } from './model.ts'
import { Shell } from './shell.tsx'
import { useAct } from './act.ts'
import type { BoardData, Config, Frame, PanelData, ProjectView } from './types.ts'

type BoardProps = { frame: Frame; project: ProjectView; config: Config; board: BoardData; panel?: PanelData | null }

const GROUPS: readonly Group[] = ['none', 'assignee', 'priority', 'epic']
type Move = Parameters<NonNullable<ComponentProps<'Board'>['onMove']>>[0]

export function ProjectBoard({ frame, project, config, board, panel }: BoardProps) {
  const t = useText()
  const visit = useVisit()
  const { act, error } = useAct()
  const [text, setText] = useRemember('', `text:${project.key}`)
  const [mine, setMine] = useRemember(false, `mine:${project.key}`)
  const [recent, setRecent] = useRemember(false, `recent:${project.key}`)
  const [group, setGroup] = useRemember('none', `group:${project.key}`)
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const base = `/${project.key}/board`
  const selected = panel?.detail.issue.key
  const back = selected ? `${base}?issue=${selected}` : base
  const canEdit = project.role >= ROLE.member
  const issues = quickly(board.issues, { text, mine, recent }, frame.me)
  const grouping = GROUPS.find((entry) => entry === group) ?? 'none'
  const view = { issues, config, grouping, t, canEdit }
  const open = (key: string) => void visit('get', get(`${base}?issue=${key}` as `/${string}/board`))
  const step = (by: number) => {
    const key = nextKey(view, selected, by)
    if (key) open(key)
  }
  const move = (detail: Move) => {
    const wanted = moveOf(view, detail)
    if (wanted) void act('post', post(`/issues/${wanted.id}/move`), { to: wanted.to, back })
  }
  return (
    <Shell frame={frame} title={project.name} active="board" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="board" back={back} />
      <Row gap={3} wrap align="between">
        <Row gap={3} wrap>
          <TextField label={t('prj.filter.text')} value={text} onChange={setText} />
          <Checkbox label={t('prj.filter.mine')} checked={mine} onChange={setMine} />
          <Checkbox label={t('prj.filter.recent')} checked={recent} onChange={setRecent} />
        </Row>
        <Row gap={3}>
          {board.sprint ? <Text tone="muted">{board.sprint.name}</Text> : null}
          <Select label={t('prj.board.group')} value={grouping} options={GROUPS.map((value) => ({ value, label: t(value === 'none' ? 'prj.group.none' : `prj.group.${value}`) }))} onChange={setGroup} />
        </Row>
      </Row>
      {error ? <Text tone="danger">{error}</Text> : null}
      <Board
        label={t('prj.tab.board')}
        columns={boardColumns(view)}
        cards={boardCards(view)}
        lanes={boardLanes(view)}
        selected={panel ? String(panel.detail.issue.id) : undefined}
        onMove={canEdit ? move : undefined}
        onOpen={(card) => {
          const issue = issues.find((entry) => String(entry.id) === card)
          if (issue) open(issue.key)
        }}
        onAdd={(column) => setCreating({ status: board.columns.find((entry) => String(entry.id) === column)?.statusIds[0] })}
      />
      <Hotkey keys="j" label={t('prj.list.next')} onPress={() => step(1)} />
      <Hotkey keys="k" label={t('prj.list.previous')} onPress={() => step(-1)} />
      {panel ? <Panel key={panel.detail.issue.id} data={panel} back={back} closed={base} onSubtask={(parent) => setCreating({ parent })} /> : null}
    </Shell>
  )
}
