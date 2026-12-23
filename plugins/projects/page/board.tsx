import { Board, Button, Callout, Empty, Hotkey, Menu, Row, SearchField, Select, Spacer, Text, ToggleChip, useRemember, useState, type ComponentProps } from '@a-cloud/ui'
import { boardAddress } from './address.ts'
import { boardLanes, GROUPS } from './board-lanes.ts'
import { besideKey, boardCards, boardColumns, moveOf, nextKey, viewOf } from './board-model.ts'
import { optionsOf, quickly, type Choice } from './board-choice.ts'
import { BoardFilter, useChoice } from './board-filter.tsx'
import { NewBoard } from './board-new.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { get, post } from './generated.ts'
import { useQuickIssue } from './quick-line.tsx'
import { ProjectHeader } from './header.tsx'
import { Panel } from './panel.tsx'
import { ROLE, useText } from './model.ts'
import { SprintState } from './board-sprint.tsx'
import { Shell } from './shell.tsx'
import { useAct, useTurn } from './act.ts'
import type { BoardData, BoardRef, Config, Frame, PanelData, ProjectView } from './types.ts'

const MOST_CARDS = 1000
const ALL = 'all'

type BoardProps = { frame: Frame; project: ProjectView; config: Config; boards: BoardRef[]; board: BoardData; quick: number[]; only: string; panel?: PanelData | null }

type Move = Parameters<NonNullable<ComponentProps<'Board'>['onMove']>>[0]

function BoardTools({ project, boards, board }: Pick<BoardProps, 'project' | 'boards' | 'board'>) {
  const t = useText()
  const visit = useTurn()
  const [adding, setAdding] = useState(false)
  const choose = (id: string) => (id === 'new' ? setAdding(true) : void visit('get', get(`/${project.key}/boards/${board.setup.id}`)))
  return (
    <>
      {boards.length > 1 ? (
        <Select label={t('prj.board.which')} compact search={boards.length > 8} value={String(board.setup.id)} options={boards.map((entry) => ({ value: String(entry.id), label: entry.name }))} onChange={(id) => void visit('get', boardAddress(project.key, { board: Number(id) }))} />
      ) : null}
      {project.role >= ROLE.admin ? <Menu label={t('prj.board.menu')} icon="more" items={[{ id: 'setup', label: t('prj.board.configure'), icon: 'settings' }, { id: 'new', label: t('prj.board.create'), icon: 'plus' }]} onChoose={choose} /> : null}
      {adding ? <NewBoard project={project} onClose={() => setAdding(false)} /> : null}
    </>
  )
}

export function ProjectBoard({ frame, project, config, boards, board, quick, only, panel }: BoardProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const { setup } = board
  const [text, setText] = useRemember('', `text:${project.key}`)
  const { choice, written, keep } = useChoice(project.key, only)
  const [group, setGroup] = useRemember('', `lanes:${setup.id}`)
  const [chosen, setChosen] = useRemember(ALL, `sprint:${setup.id}`)
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const which = { board: boards[0]?.id === setup.id ? undefined : setup.id, quick, only: written }
  const base = boardAddress(project.key, which)
  const selected = panel?.detail.issue.key
  const back = boardAddress(project.key, { ...which, issue: selected })
  const create = useQuickIssue(project, config, back)
  const [refused, setRefused] = useState('')
  const canEdit = project.role >= ROLE.member
  const sprint = board.sprints.find((entry) => String(entry.id) === chosen)
  const target = sprint ?? board.sprints[0]
  const types = [...config.types, ...board.types]
  const issues = quickly(sprint ? board.issues.filter((issue) => issue.sprintId === sprint.id) : board.issues, types, text, choice)
  const choose = (next: Choice) => void visit('get', boardAddress(project.key, { ...which, only: keep(next), issue: selected }))
  const grouping = GROUPS.find((entry) => entry === (group === '' ? setup.settings.swimlane : group)) ?? 'none'
  const view = viewOf(board, config, { issues, grouping, t, canEdit })
  const open = (key: string) => void visit('get', boardAddress(project.key, { ...which, issue: key }))
  const step = (by: number) => {
    const key = nextKey(view, selected, by)
    if (key) open(key)
  }
  const beside = (by: number) => {
    const key = besideKey(view, selected, by)
    if (key) open(key)
  }
  const move = (detail: Move) => {
    const wanted = moveOf(view, detail)
    if (wanted) void act('post', post(`/issues/${wanted.id}/move`), { to: wanted.to, back })
  }
  const add = async ({ column, title }: { column: string; title: string }) => {
    const statusId = board.columns.find((entry) => String(entry.id) === column)?.statusIds[0]
    setRefused(await create(title.trim(), { statusId, sprintId: target?.id }))
  }
  const narrow = (at: number, on: boolean) => void visit('get', boardAddress(project.key, { ...which, quick: on ? [...quick, at].sort((a, b) => a - b) : quick.filter((entry) => entry !== at) }))
  const groups = GROUPS.filter((value) => value !== 'query' || setup.settings.lanes.length > 0)
  return (
    <Shell frame={frame} title={project.name} active="board" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="board" back={back} />
      <Row gap={2} wrap>
        <SearchField label={t('prj.filter.text')} placeholder={t('prj.filter.text')} value={text} onChange={setText} />
        <BoardFilter options={optionsOf(board.issues, types)} choice={choice} me={frame.me} onChange={choose} />
        {setup.settings.quickFilters.map((filter, at) => (
          <ToggleChip key={at} label={filter.name} pressed={quick.includes(at)} onChange={(on) => narrow(at, on)} />
        ))}
        <Spacer />
        {board.sprints.length > 1 ? (
          <Select label={t('prj.field.sprint')} compact value={sprint ? chosen : ALL} options={[{ value: ALL, label: t('prj.board.allSprints') }, ...board.sprints.map((entry) => ({ value: String(entry.id), label: entry.name }))]} onChange={setChosen} />
        ) : null}
        {target ? <SprintState project={project} config={config} sprint={target} issues={board.issues} back={back} named={board.sprints.length === 1} /> : null}
        <Select label={t('prj.board.group')} compact value={grouping} options={groups.map((value) => ({ value, label: t(`prj.group.${value}`) }))} onChange={setGroup} />
        <BoardTools project={project} boards={boards} board={board} />
      </Row>
      {error || refused ? <Callout tone="danger">{error || refused}</Callout> : null}
      {board.issues.length >= MOST_CARDS ? <Text tone="muted">{t('prj.board.full', { n: MOST_CARDS })}</Text> : null}
      {setup.kind === 'scrum' && board.issues.length === 0 && quick.length === 0 ? (
        <Empty icon="board" title={t(target ? 'prj.board.emptySprint' : 'prj.board.noSprint')} body={t('prj.board.emptyBody')}>
          <Button variant="filled" onPress={() => void visit('get', get(`/${project.key}/backlog`))}>{t('prj.board.toBacklog')}</Button>
        </Empty>
      ) : (
      <Board
        label={setup.name}
        columns={boardColumns(view)}
        cards={boardCards(view)}
        lanes={boardLanes(view)}
        selected={panel ? String(panel.detail.issue.id) : undefined}
        onMove={canEdit ? move : undefined}
        onOpen={(card) => {
          const issue = issues.find((entry) => String(entry.id) === card)
          if (issue) open(issue.key)
        }}
        onQuickadd={canEdit ? (entry) => void add(entry) : undefined}
      />
      )}
      <Hotkey keys="j" label={t('prj.list.next')} onPress={() => step(1)} />
      <Hotkey keys="k" label={t('prj.list.previous')} onPress={() => step(-1)} />
      <Hotkey keys="n" label={t('prj.board.nextColumn')} onPress={() => beside(1)} />
      <Hotkey keys="p" label={t('prj.board.previousColumn')} onPress={() => beside(-1)} />
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={base} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
