import type { Config, Person, Rule, RuleAction, RuleStep } from './types.ts'
import { minutesText, nameOfDay, PRIORITIES, priorityOf, resolutionName, RESOLUTIONS, WEEK } from './model.ts'
import { firstGiven, isGiven, linkOf, makingOf, spendingOf, valueOf } from './rule-given.ts'

type Text = (key: string, values?: Record<string, string | number>) => string
type Option = { value: string; label: string }
export type Draft = Omit<Rule, 'id' | 'home'> & { id?: number }

export const EVENTS = ['created', 'moved', 'edited', 'commented', 'linked', 'unlinked', 'logged', 'attached', 'relocated', 'manual', 'called', 'sprintCreated', 'sprintStarted', 'sprintCompleted', 'versionCreated', 'released', 'daily', 'hourly', 'branched', 'committed', 'pullOpened', 'pullMerged', 'pullClosed', 'buildPassed', 'buildFailed', 'deployed'] as const
export const TOGETHER: readonly string[] = ['created', 'moved', 'edited', 'commented', 'linked', 'unlinked', 'logged', 'attached', 'relocated', 'branched', 'committed', 'pullOpened', 'pullMerged', 'pullClosed', 'buildPassed', 'buildFailed', 'deployed']
const SCOPES = ['once', 'issue', 'parent', 'children', 'linked'] as const
export const FIELDS = ['summary', 'description', 'type', 'priority', 'assignee', 'labels', 'parent', 'sprint', 'points', 'startDate', 'dueDate', 'components', 'fixVersions', 'affectedVersions', 'resolution', 'reporter', 'team', 'flag', 'originalEstimate', 'remainingEstimate', 'fields'] as const
export const ACTIONS = ['assign', 'move', 'comment', 'notify', 'watch', 'summary', 'describe', 'type', 'priority', 'label', 'unlabel', 'component', 'version', 'resolution', 'points', 'start', 'due', 'value', 'flag', 'unflag', 'sprint', 'log', 'link', 'create', 'subtask', 'clone', 'archive', 'delete', 'web'] as const
export const PLAIN: readonly string[] = ['flag', 'unflag', 'sprint', 'clone', 'archive', 'delete']
export const WRITTEN: readonly string[] = ['comment', 'summary', 'describe', 'points', 'value', 'subtask', 'create', 'log', 'web']
export const IN_A_STEP = ACTIONS.filter((kind) => !['move', 'archive', 'delete', 'clone', 'web'].includes(kind))
export const ALONE: readonly string[] = ['create', 'notify', 'web']
const MADE: readonly string[] = ['sprintCreated', 'versionCreated']
const BROAD: readonly string[] = [...MADE, 'daily', 'hourly', 'called', 'sprintStarted', 'sprintCompleted', 'released']
export const BY_THE_CLOCK: readonly string[] = ['daily', 'hourly']

const OF_AN_ISSUE: readonly string[] = ['assignee', 'reporter', 'watchers']
const action = (kind: string, argument = ''): RuleAction => ({ kind, argument })
export const step = (actions: RuleAction[], rest: Partial<RuleStep> = {}): RuleStep => ({ scope: 'issue', query: '', otherwise: false, actions, ...rest })

const ZONE = Intl.DateTimeFormat().resolvedOptions().timeZone || 'UTC'
const IN_DAYS: readonly string[] = ['due', 'start']
export const countsDays = (rule: Draft): boolean => rule.steps.some((one) => one.actions.some(({ kind, argument }) => IN_DAYS.includes(kind) || argument.includes('{today')))

export const HOURS = Array.from({ length: 24 }, (_, hour) => ({ value: String(hour), label: `${String(hour).padStart(2, '0')}:00` }))
export const EMPTY: Draft = { name: '', event: 'created', also: [], toStatusId: null, field: null, query: '', enabled: true, steps: [step([action('label')])], days: [], hour: 9, zone: ZONE, projects: [] }

export const isAlone = (one: RuleStep) => one.scope === 'once'

export function scopesFor(event: string): readonly string[] {
  if (MADE.includes(event)) return ['once']
  return BROAD.includes(event) ? SCOPES : SCOPES.filter((scope) => scope !== 'once')
}

export function scoped(one: RuleStep, scope: string): RuleStep {
  if (scope === one.scope) return one
  if (scope !== 'once') return { ...one, scope }
  const kept = one.actions.filter(({ kind, argument }) => ALONE.includes(kind) && !OF_AN_ISSUE.includes(argument))
  return { scope, query: '', otherwise: false, actions: kept.length > 0 ? kept : [action('create')] }
}

export const forEvent = (steps: RuleStep[], event: string) => steps.map((one) => (scopesFor(event).includes(one.scope) ? one : scoped(one, scopesFor(event)[0]!)))

const statusOf = (config: Config, category: string) => [...config.statuses].sort((a, b) => a.position - b.position).find((status) => status.category === category)

export function templates(config: Config, t: Text): Record<string, Partial<Draft>> {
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
    weekly: { event: 'daily', days: [0], steps: [step([action('create', JSON.stringify({ ...makingOf(firstGiven('create', config) ?? ''), summary: t('prj.rule.weekly'), tie: '' }))], { scope: 'once' })] },
    stale: { event: 'daily', query: 'statusCategory = "In Progress" AND updated < -14d', steps: [step([action('flag')])] },
  }
}

export function choicesOf(kind: string, config: Config, people: Person[], t: Text, alone = false): Option[] | null {
  const persons = people.map((person) => ({ value: person.id, label: person.name }))
  const roles = (...ids: string[]) => ids.map((id) => ({ value: id, label: t(`prj.rule.to.${id}`) }))
  const named = (all: { id: number; name: string }[]) => all.map(({ id, name }) => ({ value: String(id), label: name }))
  const known: Record<string, Option[]> = {
    assign: [{ value: '', label: t('prj.unassigned') }, ...roles('reporter', 'initiator'), ...persons],
    notify: [...(alone ? [] : roles('assignee', 'reporter', 'watchers')), ...roles('initiator'), ...persons],
    watch: [...roles('assignee', 'reporter', 'initiator'), ...persons],
    priority: PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key) })),
    move: named(config.statuses),
    type: named(config.types),
    component: named(config.components),
    version: named(config.versions.filter((version) => !version.archived)),
    resolution: RESOLUTIONS.map((value) => ({ value, label: resolutionName(value, t) })),
  }
  return known[kind] ?? null
}

export type WebCall = { to: string; method: string; path: string; body: string; headers: string }

export function callOf(argument: string): WebCall {
  const start = { to: '', method: 'POST', path: '/', body: '', headers: '' }
  try {
    return { ...start, ...(JSON.parse(argument) as Partial<WebCall>) }
  } catch {
    return start
  }
}

export const isDays = (kind: string) => kind === 'due' || kind === 'start'
export const firstOf = (kind: string, choices: Option[] | null, config: Config): string => (isDays(kind) ? '3' : (firstGiven(kind, config) ?? choices?.[0]?.value ?? ''))

export function isWhole({ kind, argument }: RuleAction): boolean {
  const isCall = ({ to, path }: WebCall) => to !== '' && path.startsWith('/')
  if (kind === 'web') return isCall(callOf(argument))
  return isGiven(kind, argument) ?? (PLAIN.includes(kind) || kind === 'assign' || argument.trim() !== '')
}

export const isReady = (draft: Draft): boolean => draft.name.trim() !== '' && draft.steps.every((one) => one.actions.length > 0 && one.actions.every(isWhole))

function givenText(kind: string, argument: string, config: Config, t: Text): string | null {
  if (kind === 'link') return `${t(`prj.link.${linkOf(argument).kind}`)} ${linkOf(argument).key}`
  if (kind === 'create') return makingOf(argument).summary
  if (kind === 'log') return minutesText(spendingOf(argument).minutes)
  if (kind === 'value') return config.fields.find((field) => field.id === valueOf(argument).field)?.name ?? ''
  return null
}

export function shown({ kind, argument }: RuleAction, config: Config, people: Person[], t: Text): string {
  const label = t(`prj.rule.${kind}`)
  if (PLAIN.includes(kind)) return label
  if (kind === 'priority') return `${label}: ${t(priorityOf(Number(argument)).key)}`
  if (kind === 'web') return `${label}: ${callOf(argument).to}${callOf(argument).path}`
  const given = givenText(kind, argument, config, t)
  if (given !== null) return `${label}: ${given}`
  const choices = choicesOf(kind, config, people, t)
  return `${label}: ${choices === null ? argument : (choices.find((choice) => choice.value === argument)?.label ?? t('prj.deletedUser'))}`
}

export const hears = (rule: Draft, event: string) => rule.event === event || rule.also.includes(event)

const eventText = (rule: Draft, config: Config, t: Text): string => [rule.event, ...rule.also].map((event) => oneEvent(event, rule, config, t)).join(` ${t('prj.rule.or')} `)

function oneEvent(event: string, rule: Draft, config: Config, t: Text): string {
  const status = config.statuses.find((entry) => entry.id === rule.toStatusId)
  if (event === 'moved' && status) return `${t('prj.rule.moved')}: ${status.name}`
  if (event === 'edited' && rule.field) return `${t('prj.rule.edited')}: ${t(`prj.activity.field.${rule.field}`)}`
  if (event === 'daily') {
    const days = rule.days.length === 0 ? t('prj.rule.daily') : WEEK.filter((day) => rule.days.includes(day)).map((day) => nameOfDay(day, t)).join(', ')
    return `${days}, ${HOURS[rule.hour]?.label ?? ''}`
  }
  return t(`prj.rule.${event}`)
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
