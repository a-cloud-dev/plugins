import { Button, List, Row, Spacer, Text, useNarrow, type ComponentProps, type Mark } from '@a-cloud/ui'
import { Avatar, ListItem } from './fitting.tsx'
import { sharesOf } from './list-columns.ts'
import { dayOf, shortDate, usePlural, useText } from './model.ts'
import { sharesOfTypes, type Advice } from './sprint-advice.ts'
import type { Asked } from './sprint-dialog.tsx'
import type { Config, IssueRow, Sprint } from './types.ts'

export const GROUP = 'issues'
const MOST_SHARES = 8

type SprintProps = { sprint: Sprint; issues: IssueRow[]; canEdit: boolean; canManage: boolean; onAsk: (asked: Asked) => void }

const sumOf = (issues: IssueRow[]) => Math.round(issues.reduce((sum, issue) => sum + (issue.points ?? 0), 0) * 10) / 10

const turnOf = (sprint: Sprint) => (sprint.state === 'active' ? 'complete' : 'start')

function useProgress(issues: IssueRow[]) {
  const t = useText()
  const resolved = issues.filter((issue) => issue.resolved)
  const points = sumOf(issues)
  const [done, total] = points > 0 ? [sumOf(resolved), points] : [resolved.length, issues.length]
  if (total === 0) return null
  return { value: done / total, label: t(points > 0 ? 'prj.backlog.pointsDone' : 'prj.release.progress', { done, total }) }
}

function useMarks({ sprint, issues }: Pick<SprintProps, 'sprint' | 'issues'>): { description?: string; trailing: Mark[] } {
  const t = useText()
  const phone = useNarrow()
  const progress = useProgress(issues)
  const state = t(`prj.sprint.${sprint.state}`)
  const dates = sprint.startsAt && sprint.endsAt ? [`${shortDate(dayOf(sprint.startsAt), t)} – ${shortDate(dayOf(sprint.endsAt), t)}`] : []
  if (phone) return { description: [dates[0] ?? state, ...(progress ? [progress.label] : [])].join(' · '), trailing: [] }
  const when: Mark = { kind: 'text', text: [state, ...dates].join(' · '), tone: 'muted' }
  return { trailing: [when, ...(progress ? [{ kind: 'progress' as const, ...progress }, { kind: 'text' as const, text: progress.label, tone: 'muted' as const }] : [])] }
}

type LineProps = SprintProps & { isOpen: boolean; onTurn: () => void; onMove: ComponentProps<'List'>['onMove'] }

export function SprintLine({ sprint, issues, canEdit, canManage, isOpen, onAsk, onTurn, onMove }: LineProps) {
  const t = useText()
  const marks = useMarks({ sprint, issues })
  const turn = turnOf(sprint)
  const start = { id: turn, icon: turn === 'start' ? 'play' as const : 'accept' as const, label: t(`prj.sprint.${turn}`), disabled: turn === 'start' && issues.length === 0 }
  const actions = [{ id: 'edit', icon: 'edit' as const, label: t('prj.sprint.edit') }, ...(canManage && !isOpen ? [start] : [])]
  const drop = canEdit && !isOpen ? { id: String(sprint.id), group: GROUP, onMove } : {}
  return (
    <List {...(isOpen ? {} : { label: sprint.name })} {...drop}>
      <ListItem
        title={sprint.name}
        oneLine
        {...marks}
        leading={[{ kind: 'icon', icon: isOpen ? 'arrow-down' : 'arrow-right', label: t(isOpen ? 'prj.sprint.hide' : 'prj.sprint.show') }]}
        expanded={isOpen}
        {...(canEdit ? { actions, onAction: (id: string) => onAsk({ kind: id === 'edit' ? 'edit' : turn, sprint }) } : {})}
        onPress={onTurn}
      />
    </List>
  )
}

function useLoad(sprint: Sprint, issues: IssueRow[], config: Config): string {
  const t = useText()
  const plural = usePlural()
  const points = sumOf(issues)
  const over = sprint.capacity ? Math.round((points - sprint.capacity) * 10) / 10 : 0
  const load = sprint.capacity ? [t('prj.backlog.ofCapacity', { points, capacity: sprint.capacity })] : []
  const kinds = sprint.state === 'planned' ? sharesOfTypes(issues, config.types) : ''
  return [plural('prj.backlog.issues', issues.length), ...load, ...(over > 0 ? [plural('prj.sprint.tooMuch', over)] : []), ...(kinds === '' ? [] : [kinds])].join(' · ')
}

function Faces({ issues }: { issues: IssueRow[] }) {
  const t = useText()
  const nobody = t('prj.unassigned')
  const shares = sharesOf(issues, nobody)
  if (shares.length < 2) return null
  return (
    <Row gap={3} wrap>
      {shares.slice(0, MOST_SHARES).map(([name, sum]) => (
        <Row key={name} gap={1}>
          <Avatar {...(name === nobody ? {} : { name })} label={`${name}: ${sum}`} />
          <Text tone="muted">{String(sum)}</Text>
        </Row>
      ))}
    </Row>
  )
}

function AdviceLine({ advice: { usual, points, by, unsized } }: { advice: Advice }) {
  const t = useText()
  const plural = usePlural()
  const told = t('prj.advice.over', { n: usual.sprints, low: usual.low, high: usual.high, points, by })
  return <Text tone="muted">{[told, unsized > 0 ? plural('prj.advice.unsized', unsized) : ''].filter(Boolean).join(' ')}</Text>
}

export function SprintFacts({ sprint, issues, config, advice, canManage, onAsk }: Omit<SprintProps, 'canEdit'> & { config: Config; advice: Advice | null }) {
  const t = useText()
  const phone = useNarrow()
  const turn = turnOf(sprint)
  const load = useLoad(sprint, issues, config)
  return (
    <>
      {sprint.goal === '' ? null : <Text>{sprint.goal}</Text>}
      <Row gap={3} wrap>
        <Text tone="muted">{load}</Text>
        <Spacer />
        {phone ? null : <Faces issues={issues} />}
        {canManage && issues.length > 0 ? <Button variant="outlined" onPress={() => onAsk({ kind: turn, sprint })}>{t(`prj.sprint.${turn}`)}</Button> : null}
      </Row>
      {advice ? <AdviceLine advice={advice} /> : null}
    </>
  )
}
