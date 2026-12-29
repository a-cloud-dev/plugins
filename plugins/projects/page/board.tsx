import { Button, Callout, Empty, Row, Spacer, Text, useNarrow, useRemember, useState, type ComponentProps } from '@a-cloud/ui'
import { Cursor } from './cursor.tsx'
import { Board } from './fitting.tsx'
import { Key } from './key.tsx'
import { boardAddress } from './address.ts'
import { GROUPS } from './board-lanes.ts'
import { useBoard, useBoardView } from './board-view.ts'
import { besideKey, moveOf, orderedKeys } from './board-model.ts'
import { optionsOf, type Choice } from './board-choice.ts'
import { BoardFilter, useChoice } from './board-filter.tsx'
import { ALL, BoardTools } from './board-tools.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { get, post } from './generated.ts'
import { useQuickIssue } from './quick-line.tsx'
import { ProjectHeader } from './header.tsx'
import { Panel } from './panel.tsx'
import { ROLE, useAmount, useText } from './model.ts'
import { Shell } from './shell.tsx'
import { BESIDE, useAct, useTurn } from './act.ts'
import { useNarrowing } from './finding.ts'
import type { BoardRef, Config, Frame, LeanBoard, PanelData, ProjectView } from './types.ts'

type BoardProps = { frame: Frame; project: ProjectView; config: Config; boards: BoardRef[]; board: LeanBoard; quick: number[]; only: string; panel?: PanelData | null }

type Move = Parameters<NonNullable<ComponentProps<'Board'>['onMove']>>[0]

export function ProjectBoard({ frame, project, config, boards, board: lean, quick, only, panel }: BoardProps) {
  const t = useText()
  const count = useAmount()
  const isNarrow = useNarrow()
  const visit = useTurn()
  const { act, error } = useAct()
  const board = useBoard(lean)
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
  const choose = (next: Choice) => void visit('get', boardAddress(project.key, { ...which, only: keep(next), issue: selected }))
  const grouping = GROUPS.find((entry) => entry === (group === '' ? setup.settings.swimlane : group)) ?? 'none'
  const { view, columns, cards, lanes } = useBoardView(board, config, { sprint: sprint?.id, text, choice, grouping, canEdit })
  const open = (key: string) => void visit('get', boardAddress(project.key, { ...which, issue: key }), undefined, BESIDE)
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
    const summary = title.trim()
    const error = await create(summary, { statusId, sprintId: target?.id })
    setRefused(error === '' ? '' : t('prj.refused.created', { error, summary }))
  }
  const kinds = config.types.filter((type) => choice.types.includes(type.name))
  const narrow = (at: number, on: boolean) => void visit('get', boardAddress(project.key, { ...which, quick: on ? [...quick, at].sort((a, b) => a - b) : quick.filter((entry) => entry !== at) }))
  const groups = GROUPS.filter((value) => value !== 'query' || setup.settings.lanes.length > 0)
  const finding = useNarrowing(text, setText)
  return (
    <Shell frame={frame} title={project.name} active="board" back={back} current={project} finding={finding} kind={kinds.length === 1 ? String(kinds[0]!.id) : undefined} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="board" back={back} />
      <Row gap={2} wrap={!isNarrow}>
        <BoardFilter options={optionsOf(board.issues, types)} choice={choice} me={frame.me} onChange={choose} ready={setup.settings.quickFilters.map((filter) => filter.name)} quick={quick} onQuick={narrow} tight={selected !== undefined} />
        {isNarrow ? null : <Spacer />}
        <BoardTools project={project} config={config} boards={boards} board={board} back={back} target={target} chosen={sprint ? chosen : ALL} onSprint={setChosen} groups={groups} grouping={grouping} onGroup={setGroup} tight={selected !== undefined} />
      </Row>
      {error || refused ? <Callout tone="danger">{error || refused}</Callout> : null}
      {board.cut ? <Text tone="muted">{t('prj.board.full', { n: count(board.issues.length) })}</Text> : null}
      {setup.kind === 'scrum' && board.issues.length === 0 && quick.length === 0 ? (
        <Empty icon="board" title={t(target ? 'prj.board.emptySprint' : 'prj.board.noSprint')} body={t('prj.board.emptyBody')}>
          <Button variant="filled" onPress={() => void visit('get', get(`/${project.key}/backlog`))}>{t('prj.board.toBacklog')}</Button>
        </Empty>
      ) : (
      <Board
        label={setup.name}
        columns={columns}
        cards={cards}
        lanes={lanes}
        selected={panel ? String(panel.detail.issue.id) : undefined}
        onMove={canEdit ? move : undefined}
        onOpen={(card) => {
          const issue = view.issues.find((entry) => String(entry.id) === card)
          if (issue) open(issue.key)
        }}
        onQuickadd={canEdit ? (entry) => void add(entry) : undefined}
      />
      )}
      <Cursor keys={orderedKeys(view)} selected={selected} onOpen={open} />
      <Key keys="n" label={t('prj.board.nextColumn')} onPress={() => beside(1)} />
      <Key keys="p" label={t('prj.board.previousColumn')} onPress={() => beside(-1)} />
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={base} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
