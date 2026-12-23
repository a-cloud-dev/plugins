import { Board, Button, Callout, Empty, Row, SearchField, Spacer, Text, useNarrow, useRemember, useState, type ComponentProps } from '@a-cloud/ui'
import { Key } from './key.tsx'
import { boardAddress } from './address.ts'
import { boardLanes, GROUPS } from './board-lanes.ts'
import { besideKey, boardCards, boardColumns, moveOf, nextKey, viewOf } from './board-model.ts'
import { optionsOf, quickly, type Choice } from './board-choice.ts'
import { BoardFilter, useChoice } from './board-filter.tsx'
import { ALL, BoardTools } from './board-tools.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { get, post } from './generated.ts'
import { useQuickIssue } from './quick-line.tsx'
import { ProjectHeader } from './header.tsx'
import { Panel } from './panel.tsx'
import { ROLE, useText } from './model.ts'
import { Shell } from './shell.tsx'
import { useAct, useTurn } from './act.ts'
import type { BoardData, BoardRef, Config, Frame, PanelData, ProjectView } from './types.ts'

const MOST_CARDS = 1000

type BoardProps = { frame: Frame; project: ProjectView; config: Config; boards: BoardRef[]; board: BoardData; quick: number[]; only: string; panel?: PanelData | null }

type Move = Parameters<NonNullable<ComponentProps<'Board'>['onMove']>>[0]

export function ProjectBoard({ frame, project, config, boards, board, quick, only, panel }: BoardProps) {
  const t = useText()
  const isNarrow = useNarrow()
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
      <Row gap={2} wrap={!isNarrow}>
        <SearchField label={t('prj.filter.text')} placeholder={t('prj.filter.text')} value={text} onChange={setText} />
        <BoardFilter options={optionsOf(board.issues, types)} choice={choice} me={frame.me} onChange={choose} ready={setup.settings.quickFilters.map((filter) => filter.name)} quick={quick} onQuick={narrow} />
        {isNarrow ? null : <Spacer />}
        <BoardTools project={project} config={config} boards={boards} board={board} back={back} target={target} chosen={sprint ? chosen : ALL} onSprint={setChosen} groups={groups} grouping={grouping} onGroup={setGroup} tight={selected !== undefined} />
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
      <Key keys="j" label={t('prj.list.next')} onPress={() => step(1)} />
      <Key keys="k" label={t('prj.list.previous')} onPress={() => step(-1)} />
      <Key keys="n" label={t('prj.board.nextColumn')} onPress={() => beside(1)} />
      <Key keys="p" label={t('prj.board.previousColumn')} onPress={() => beside(-1)} />
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={base} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
