import type { ComponentProps, Mark } from '@a-cloud/ui'
import { fieldOf } from './own-columns.ts'
import { writtenIn } from './cell-edit.ts'
import { PRIORITIES, priorityMark, statusSignal } from './model.ts'
import type { Config, IssueRow, Names, Offer, Person, Status } from './types.ts'

type Text = (key: string) => string
type Cell = ComponentProps<'Table'>['rows'][number]['cells'][number]
type Choosable = Extract<Cell, { value: string } | { day: string | null } | { edit: true }>
type Choices = NonNullable<ComponentProps<'Table'>['columns'][number]['choices']>

const MOST_CHOICES = 500

export type Editing = {
  mayEdit: (issue: IssueRow) => boolean
  peopleOf: (issue: IssueRow) => readonly Person[]
  offers: readonly Offer[]
  config?: Config | undefined
}

export const statusMark = (status: Status, all: readonly Status[]): Mark => ({ kind: 'chip', tinted: true, label: status.name, signal: statusSignal(status, all) })

function marksOf(cell: Cell): Mark[] {
  if (Array.isArray(cell)) return cell
  return typeof cell === 'object' && 'kind' in cell ? [cell] : []
}

function mostUsed(all: readonly Choices[]): Choices | undefined {
  const uses = new Map<Choices, number>()
  for (const choices of all) uses.set(choices, (uses.get(choices) ?? 0) + 1)
  return [...uses].sort((a, b) => b[1] - a[1])[0]?.[0]
}

function useOnce() {
  const made = new Map<string, Choices>()
  return (key: string, make: () => Choices): Choices => {
    const held = made.get(key) ?? make()
    made.set(key, held)
    return held
  }
}

export function choosing({ mayEdit, peopleOf, offers, config }: Editing, issues: readonly IssueRow[], names: Names, t: Text) {
  const once = useOnce()
  const steps = new Map(offers.flatMap(({ to, issues: ids }) => ids.map((id) => [id, to] as const)))
  const crews = new Map<readonly Person[], number>()
  const priorities = PRIORITIES.map(({ value, key }) => ({ value: String(value), label: t(key), mark: priorityMark(value, '') }))
  const statuses = (issue: IssueRow): Choices | null => {
    const to = steps.get(issue.id) ?? []
    if (to.length === 0) return null
    const open = names.statuses.filter(({ id }) => id === issue.statusId || to.includes(id))
    return once(`status:${open.map(({ id }) => id).join()}`, () => open.map((status) => ({ value: String(status.id), label: status.name, mark: statusMark(status, names.statuses) })))
  }
  const people = (issue: IssueRow): Choices => {
    const crew = peopleOf(issue)
    if (!crews.has(crew)) crews.set(crew, crews.size)
    const isAway = issue.assigneeId !== null && !crew.some(({ id }) => id === issue.assigneeId)
    const away = isAway ? [{ id: issue.assigneeId ?? '', name: issue.assigneeName ?? '' }] : []
    return once(`people:${crews.get(crew)}:${isAway ? issue.assigneeId : ''}`, () => [
      { value: '', label: t('prj.unassigned'), mark: { kind: 'avatar', label: t('prj.unassigned') } },
      ...[...crew.slice(0, MOST_CHOICES - 2), ...away].map(({ id, name }) => ({ value: id, label: name, mark: { kind: 'avatar', name } as const })),
    ])
  }
  const choicesOf = (issue: IssueRow, column: string): Choices | null => {
    if (!mayEdit(issue)) return null
    if (column === 'status') return statuses(issue)
    if (column === 'assignee') return people(issue)
    return column === 'priority' ? priorities : null
  }
  const shared = new Map(['status', 'assignee', 'priority'].map((column) => [column, mostUsed(issues.map((issue) => choicesOf(issue, column)).filter((choices) => choices !== null))]))
  const cellOf = (issue: IssueRow, column: string, read: Cell): Choosable | null => {
    if (!mayEdit(issue)) return null
    if (column === 'due') return { day: issue.dueDate, ...(issue.dueDate === null ? {} : { marks: marksOf(read) }) }
    if (column === 'points' || fieldOf(column, config)) return { text: writtenIn(issue, column, t), edit: true }
    const choices = choicesOf(issue, column)
    if (choices === null) return null
    return { value: writtenIn(issue, column, t), ...(column === 'priority' ? { marks: marksOf(read) } : {}), ...(choices === shared.get(column) ? {} : { choices }) }
  }
  return { cellOf, shared }
}

export const assigneeLook = (issue: IssueRow, t: Text): Mark => (issue.assigneeId === null ? { kind: 'text', text: t('prj.unassigned'), tone: 'muted' } : { kind: 'avatar', ...(issue.assigneeName === null ? { label: t('prj.unassigned') } : { name: issue.assigneeName }), showName: true })
