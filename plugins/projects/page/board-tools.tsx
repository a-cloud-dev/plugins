import { Menu, Select, useNarrow, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { boardAddress } from './address.ts'
import type { Group } from './board-lanes.ts'
import { NewBoard } from './board-new.tsx'
import { CompleteSprint, daysLeft, mayComplete, SprintState } from './board-sprint.tsx'
import { get } from './generated.ts'
import { ROLE, useText } from './model.ts'
import type { BoardData, BoardRef, Config, ProjectView, Sprint } from './types.ts'

export const ALL = 'all'

type ToolsProps = {
  project: ProjectView
  config: Config
  boards: BoardRef[]
  board: BoardData
  back: string
  target?: Sprint
  chosen: string
  onSprint: (sprint: string) => void
  groups: readonly Group[]
  grouping: Group
  tight: boolean
  onGroup: (group: string) => void
}

const optional = <T,>(shown: boolean, items: T[]): T[] => (shown ? items : [])

export function BoardTools(props: ToolsProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const visit = useTurn()
  const [adding, setAdding] = useState(false)
  const [completing, setCompleting] = useState(false)
  const { project, config, boards, board, back, target, chosen, onSprint, groups, grouping, onGroup, tight } = props
  const phone = tight || isNarrow
  const sprints = board.sprints.length > 1 ? [{ value: ALL, label: t('prj.board.allSprints') }, ...board.sprints.map((entry) => ({ value: String(entry.id), label: entry.name }))] : []
  const lanes = groups.map((value) => ({ value, label: t(`prj.group.${value}`) }))
  const left = target ? daysLeft(target, t) : ''
  const items = [
    ...optional(phone && target !== undefined && mayComplete(project), [{ id: 'complete', label: [t('prj.sprint.complete'), left].filter(Boolean).join(' · ') }]),
    ...optional(phone, sprints.map(({ value, label }, at) => ({ id: `sprint:${value}`, label, checked: value === chosen, separator: at === 0 }))),
    ...optional(phone, lanes.map(({ value, label }, at) => ({ id: `group:${value}`, label: value === 'none' ? label : `${t('prj.board.group')}: ${label}`, checked: value === grouping, separator: at === 0 }))),
    ...optional(project.role >= ROLE.admin, [{ id: 'setup', label: t('prj.board.configure'), icon: 'settings' as const, separator: phone }, { id: 'new', label: t('prj.board.create'), icon: 'plus' as const }]),
  ]
  const choose = (id: string) => {
    const [kind = '', value = ''] = id.split(':')
    if (kind === 'complete') setCompleting(true)
    if (kind === 'sprint') onSprint(value)
    if (kind === 'group') onGroup(value)
    if (kind === 'new') setAdding(true)
    if (kind === 'setup') void visit('get', get(`/${project.key}/boards/${board.setup.id}`))
  }
  return (
    <>
      {!phone && sprints.length > 0 ? <Select label={t('prj.field.sprint')} compact value={chosen} options={sprints} onChange={onSprint} /> : null}
      {!phone && target ? <SprintState project={project} sprint={target} named={sprints.length === 0} onComplete={() => setCompleting(true)} /> : null}
      {phone ? null : <Select label={t('prj.board.group')} compact value={grouping} options={lanes} onChange={onGroup} />}
      {boards.length > 1 ? (
        <Select label={t('prj.board.which')} compact search={boards.length > 8} value={String(board.setup.id)} options={boards.map((entry) => ({ value: String(entry.id), label: entry.name }))} onChange={(id) => void visit('get', boardAddress(project.key, { board: Number(id) }))} />
      ) : null}
      {items.length > 0 ? <Menu label={t('prj.board.menu')} icon="more" items={items} onChoose={choose} /> : null}
      {adding ? <NewBoard project={project} onClose={() => setAdding(false)} /> : null}
      {completing && target ? <CompleteSprint project={project} config={config} sprint={target} issues={board.issues} back={back} onClose={() => setCompleting(false)} /> : null}
    </>
  )
}
