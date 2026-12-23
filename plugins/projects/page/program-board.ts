import type { ComponentProps } from '@a-cloud/ui'
import { assigneeMark, dayOf, shortDate, typeMark } from './model.ts'
import type { Text } from './report-lines.ts'
import type { Config, IssueRow, ProgramData, ProjectView, SprintLoad } from './types.ts'

const MOST_COLUMNS = 20

export type Iteration = { id: string; startsAt: number | null; endsAt: number | null; sprints: SprintLoad[] }

type Card = ComponentProps<'Board'>['cards'][number]

function overlaps(iteration: Iteration, sprint: SprintLoad): boolean {
  const [from, to, start, end] = [iteration.startsAt ?? 0, iteration.endsAt ?? 0, sprint.startsAt ?? 0, sprint.endsAt ?? 0]
  const common = Math.min(to, end) - Math.max(from, start)
  return common * 2 >= Math.min(to - from, end - start)
}

export function iterationsOf(sprints: SprintLoad[]): Iteration[] {
  const found: Iteration[] = []
  const hasDates = (sprint: SprintLoad) => sprint.startsAt !== null && sprint.endsAt !== null
  const isFree = (iteration: Iteration, sprint: SprintLoad) => iteration.sprints.every((held) => held.projectId !== sprint.projectId)
  const dated = sprints.filter(hasDates).sort((a, b) => a.startsAt! - b.startsAt! || a.id - b.id)
  for (const sprint of dated) {
    const fitting = found.find((iteration) => isFree(iteration, sprint) && overlaps(iteration, sprint))
    if (fitting) fitting.sprints.push(sprint)
    else found.push({ id: `s${sprint.id}`, startsAt: sprint.startsAt, endsAt: sprint.endsAt, sprints: [sprint] })
  }
  for (const sprint of sprints.filter((entry) => !hasDates(entry))) {
    const fitting = found.find((iteration) => iteration.startsAt === null && isFree(iteration, sprint))
    if (fitting) fitting.sprints.push(sprint)
    else found.push({ id: `s${sprint.id}`, startsAt: null, endsAt: null, sprints: [sprint] })
  }
  return found.slice(0, MOST_COLUMNS)
}

export type Wait = { key: string; verdict: 'ready' | 'same' | 'late' | 'unplanned' }

export function waitsOf(program: ProgramData, iterations: Iteration[]): Map<number, Wait[]> {
  const place = new Map(iterations.flatMap((iteration, at) => iteration.sprints.map((sprint) => [sprint.id, at] as const)))
  const own = new Map(program.issues.map((issue) => [issue.id, issue]))
  const waits = new Map<number, Wait[]>()
  for (const { issue, key, sprintId } of program.blockers) {
    const held = own.get(issue)
    const at = place.get(held?.sprintId ?? 0)
    if (held === undefined || held.resolved || at === undefined) continue
    const first = sprintId === null ? undefined : place.get(sprintId)
    const verdict = first === undefined ? 'unplanned' : first > at ? 'late' : first === at ? 'same' : 'ready'
    waits.set(issue, [...(waits.get(issue) ?? []), { key, verdict }])
  }
  return waits
}

export const isLate = ({ verdict }: Wait): boolean => verdict === 'late' || verdict === 'unplanned'

export function columnsOf(iterations: Iteration[], t: Text) {
  return iterations.map(({ id, startsAt, endsAt, sprints }) => ({ id, title: startsAt !== null && endsAt !== null ? `${shortDate(dayOf(startsAt), t)} – ${shortDate(dayOf(endsAt), t)}` : sprints.length === 1 ? sprints[0]!.name.slice(0, 200) : t('prj.plan.noDates') }))
}

type Shown = { issues: IssueRow[]; iterations: Iteration[]; waits: Map<number, Wait[]>; types: Config['types']; t: Text }

export function cardsOf({ issues, iterations, waits, types, t }: Shown): Card[] {
  const sprints = new Map(iterations.flatMap((iteration) => iteration.sprints.map((sprint) => [sprint.id, { column: iteration.id, name: sprint.name }] as const)))
  return issues.flatMap((issue): Card[] => {
    const place = sprints.get(issue.sprintId ?? 0)
    if (place === undefined) return []
    const held = waits.get(issue.id) ?? []
    const marks = held.slice(0, 3).map((wait) => ({ kind: 'text', text: t(`prj.program.${wait.verdict}`, { key: wait.key }), tone: isLate(wait) ? 'danger' : 'muted' }) as const)
    return [{ id: String(issue.id), column: place.column, lane: String(issue.projectId), title: issue.summary, meta: `${issue.key} · ${place.name}`.slice(0, 200), struck: issue.resolved, leading: [typeMark(types.find((type) => type.id === issue.typeId))], trailing: [assigneeMark(issue, t('prj.unassigned'))], ...(marks.length > 0 ? { marks } : {}), ...(held.some(isLate) ? { signal: 'red' } : {}) }]
  })
}

export const lanesOf = (projects: ProjectView[]) => projects.map((project) => ({ id: String(project.id), title: project.name }))
