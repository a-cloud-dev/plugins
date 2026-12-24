import type { Config, Person, Rule, RuleAction, RuleStep } from './types.ts'
import { PRIORITIES, priorityOf } from './model.ts'

type Text = (key: string, values?: Record<string, string | number>) => string
type Option = { value: string; label: string }
export type Draft = Omit<Rule, 'id' | 'home'> & { id?: number }

export const EVENTS = ['created', 'moved', 'edited', 'commented', 'sprintStarted', 'sprintCompleted', 'released', 'daily', 'branched', 'committed', 'pullOpened', 'pullMerged', 'pullClosed', 'buildPassed', 'buildFailed', 'deployed'] as const
export const SCOPES = ['issue', 'parent', 'children', 'linked'] as const
export const FIELDS = ['summary', 'description', 'type', 'priority', 'assignee', 'labels', 'parent', 'sprint', 'points', 'startDate', 'dueDate', 'components', 'fixVersions'] as const
export const ACTIONS = ['assign', 'move', 'priority', 'label', 'unlabel', 'comment', 'notify', 'due', 'flag', 'unflag', 'subtask', 'sprint', 'web'] as const
export const PLAIN: readonly string[] = ['flag', 'unflag', 'sprint']

const action = (kind: string, argument = ''): RuleAction => ({ kind, argument })
export const step = (actions: RuleAction[], rest: Partial<RuleStep> = {}): RuleStep => ({ scope: 'issue', query: '', otherwise: false, actions, ...rest })

export const EMPTY: Draft = { name: '', event: 'created', toStatusId: null, field: null, query: '', enabled: true, steps: [step([action('label')])], projects: [] }

const statusOf = (config: Config, category: string) => [...config.statuses].sort((a, b) => a.position - b.position).find((status) => status.category === category)

export function templates(config: Config): Record<string, Partial<Draft>> {
  const started = statusOf(config, 'progress')
  const done = statusOf(config, 'done')
  const move = (status: { id: number } | undefined) => [action('move', String(status?.id ?? ''))]
  return {
    bugs: { event: 'created', query: 'type = Bug', steps: [step([action('priority', '4')])] },
    parent: { event: 'moved', toStatusId: started?.id ?? null, steps: [step(move(started), { scope: 'parent', query: 'statusCategory = "To Do"' })] },
    children: { event: 'moved', toStatusId: done?.id ?? null, steps: [step(move(done), { scope: 'children', query: 'statusCategory != Done' })] },
    overdue: { event: 'daily', query: 'due < startOfDay() AND statusCategory != Done', steps: [step([action('notify', 'assignee')])] },
    branched: { event: 'branched', query: 'statusCategory = "To Do"', steps: [step(move(started))] },
    merged: { event: 'pullMerged', query: 'statusCategory != Done', steps: [step(move(done))] },
    stale: { event: 'daily', query: 'statusCategory = "In Progress" AND updated < -14d', steps: [step([action('flag')])] },
  }
}

export function choicesOf(kind: string, config: Config, people: Person[], t: Text): Option[] | null {
  const persons = people.map((person) => ({ value: person.id, label: person.name }))
  const known: Record<string, Option[]> = {
    assign: [{ value: '', label: t('prj.unassigned') }, { value: 'reporter', label: t('prj.field.reporter') }, ...persons],
    notify: [...['assignee', 'reporter', 'watchers'].map((id) => ({ value: id, label: t(`prj.rule.to.${id}`) })), ...persons],
    priority: PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key) })),
    move: config.statuses.map((status) => ({ value: String(status.id), label: status.name })),
  }
  return known[kind] ?? null
}

export type WebCall = { to: string; method: string; path: string; body: string }

export function callOf(argument: string): WebCall {
  const start = { to: '', method: 'POST', path: '/', body: '' }
  try {
    return { ...start, ...(JSON.parse(argument) as Partial<WebCall>) }
  } catch {
    return start
  }
}

export const firstOf = (kind: string, choices: Option[] | null): string => (kind === 'due' ? '3' : (choices?.[0]?.value ?? ''))

export function isReady(draft: Draft): boolean {
  const isCall = ({ to, path }: WebCall) => to !== '' && path.startsWith('/')
  const filled = ({ kind, argument }: RuleAction) => (kind === 'web' ? isCall(callOf(argument)) : isFilled(kind, argument))
  const isFilled = (kind: string, argument: string) => PLAIN.includes(kind) || kind === 'assign' || argument.trim() !== ''
  return draft.name.trim() !== '' && draft.steps.every((one) => one.actions.length > 0 && one.actions.every(filled))
}

function shown({ kind, argument }: RuleAction, config: Config, people: Person[], t: Text): string {
  const label = t(`prj.rule.${kind}`)
  if (PLAIN.includes(kind)) return label
  if (kind === 'priority') return `${label}: ${t(priorityOf(Number(argument)).key)}`
  if (kind === 'web') return `${label}: ${callOf(argument).to}${callOf(argument).path}`
  const choices = choicesOf(kind, config, people, t)
  return `${label}: ${choices === null ? argument : (choices.find((choice) => choice.value === argument)?.label ?? t('prj.deletedUser'))}`
}

export function eventText(rule: Draft, config: Config, t: Text): string {
  const status = config.statuses.find((entry) => entry.id === rule.toStatusId)
  if (rule.event === 'moved' && status) return `${t('prj.rule.moved')}: ${status.name}`
  if (rule.event === 'edited' && rule.field) return `${t('prj.rule.edited')}: ${t(`prj.activity.field.${rule.field}`)}`
  return t(`prj.rule.${rule.event}`)
}

const kindsOf = (rule: Rule, t: Text) => [...new Set(rule.steps.flatMap((one) => one.actions).map((one) => t(`prj.rule.${one.kind}`)))].join(', ')

export function describe(rule: Rule, config: Config, people: Person[], t: Text): string {
  if (rule.home !== null) {
    const from = rule.home === '' ? t('prj.rule.fromElsewhere') : t('prj.rule.from', { project: rule.home })
    return `${from} · ${t(`prj.rule.${rule.event}`)} → ${kindsOf(rule, t)}`.slice(0, 300)
  }
  const actions = rule.steps.flatMap((one) => one.actions).map((one) => shown(one, config, people, t))
  const reach = rule.projects.length > 0 ? `${t(rule.projects.length === 1 ? 'prj.rule.reachOne' : 'prj.rule.reach', { n: rule.projects.length })} · ` : ''
  return `${reach}${eventText(rule, config, t)} → ${actions.join(', ')}`.slice(0, 300)
}
