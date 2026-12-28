import { useT, type IconName, type Mark, type Signal } from '@a-cloud/ui'
import type { IssueRow, IssueType, ProjectView, Rights, Status } from './types.ts'

export const ROLE = { viewer: 1, member: 2, admin: 3 } as const

export const DAY_SECONDS = 86400

export const PRIORITIES: readonly { value: number; key: string; icon: IconName; signal: Signal }[] = [
  { value: 5, key: 'prj.priority.highest', icon: 'priority-highest', signal: 'red' },
  { value: 4, key: 'prj.priority.high', icon: 'priority-high', signal: 'orange' },
  { value: 3, key: 'prj.priority.medium', icon: 'priority-medium', signal: 'amber' },
  { value: 2, key: 'prj.priority.low', icon: 'priority-low', signal: 'blue' },
  { value: 1, key: 'prj.priority.lowest', icon: 'priority-lowest', signal: 'gray' },
]

const RESOLUTION_KEYS: Record<string, string> = { Done: 'prj.resolution.done', "Won't do": 'prj.resolution.dropped', Duplicate: 'prj.resolution.duplicate', 'Cannot reproduce': 'prj.resolution.unseen' }
export const RESOLUTIONS = Object.keys(RESOLUTION_KEYS)

export function resolutionName(value: string, t: (key: string) => string): string {
  const key = RESOLUTION_KEYS[value]
  return key ? t(key) : value
}

const TYPE_LOOKS: Record<string, { icon: IconName; signal: Signal }> = {
  bookmark: { icon: 'bookmark', signal: 'green' },
  task_alt: { icon: 'task', signal: 'blue' },
  checklist: { icon: 'checklist', signal: 'blue' },
  bug_report: { icon: 'bug', signal: 'red' },
  bolt: { icon: 'bolt', signal: 'violet' },
  subdirectory_arrow_right: { icon: 'subtask', signal: 'blue' },
  flag: { icon: 'flag', signal: 'orange' },
  rocket_launch: { icon: 'rocket', signal: 'teal' },
}

const LABEL_SIGNALS: readonly Signal[] = ['blue', 'green', 'violet', 'orange', 'teal', 'pink', 'indigo', 'amber']

export const LINK_KINDS = ['blocks', 'relates', 'duplicates', 'clones'] as const

export function priorityOf(value: number) {
  return PRIORITIES.find((entry) => entry.value === value) ?? PRIORITIES[2]!
}

export function typeLook(type: IssueType | undefined): { icon: IconName; signal: Signal } {
  return TYPE_LOOKS[type?.icon ?? ''] ?? { icon: 'task', signal: 'gray' }
}

export function statusSignal(status: Status | undefined, all: readonly Status[]): Signal {
  if (!status || status.category === 'todo') return 'gray'
  if (status.category === 'done') return 'green'
  const first = all.filter((entry) => entry.category === 'progress' && entry.projectId === status.projectId).sort((a, b) => a.position - b.position)[0]
  return first === undefined || first.id === status.id ? 'amber' : 'indigo'
}

export function labelSignal(name: string): Signal {
  const sum = [...name].reduce((total, letter) => total + letter.codePointAt(0)!, 0)
  return LABEL_SIGNALS[sum % LABEL_SIGNALS.length]!
}

export const isFault = (type: IssueType | undefined): boolean => typeLook(type).icon === 'bug'

export function typeMark(type: IssueType | undefined): Mark {
  return { kind: 'icon', label: type?.name ?? '', ...typeLook(type) }
}

export function priorityMark(value: number, label: string): Mark {
  const { icon, signal } = priorityOf(value)
  return { kind: 'icon', label, icon, signal, framed: true }
}

export const USUAL_PRIORITY = 3

export function unusualPriority(value: number, t: (key: string) => string): Mark[] {
  return value === USUAL_PRIORITY ? [] : [priorityMark(value, t(priorityOf(value).key))]
}

export function stateMarks(issue: IssueRow, t: (key: string) => string): Mark[] {
  return [
    ...(issue.flagged ? [{ kind: 'icon', icon: 'flag', label: t('prj.issue.flagged'), signal: 'red' } as const] : []),
    ...(issue.securityId === null ? [] : [{ kind: 'icon', icon: 'lock', label: t('prj.security.locked') } as const]),
  ]
}

export function assigneeMark(issue: IssueRow, unassigned: string): Mark {
  return issue.assigneeName === null ? { kind: 'avatar', label: unassigned } : { kind: 'avatar', name: issue.assigneeName }
}

export function parentMark(issue: IssueRow): Mark | null {
  return issue.parentKey === null ? null : { kind: 'tag', strong: true, label: (issue.parentSummary ?? issue.parentKey).slice(0, 100), signal: labelSignal(issue.parentKey) }
}

export function epicMark(issue: IssueRow, t: (key: string) => string): Mark | null {
  const parent = parentMark(issue)
  return parent?.kind !== 'tag' ? null : { kind: 'icon', icon: 'bolt', label: `${t('prj.field.epic')}: ${parent.label}`.slice(0, 100), signal: parent.signal }
}

export function minutesText(minutes: number | null): string {
  if (minutes === null) return ''
  const days = Math.floor(minutes / 480)
  const hours = Math.floor((minutes % 480) / 60)
  const rest = minutes % 60
  return [days ? `${days}d` : '', hours ? `${hours}h` : '', rest ? `${rest}m` : ''].filter(Boolean).join(' ') || '0m'
}

export function parseMinutes(text: string): number | null | undefined {
  const trimmed = text.trim()
  if (trimmed === '') return null
  const hours = /^(\d+)?(?:[.,](\d+))?\s*h?$/i.exec(trimmed)
  if (hours && /\d/.test(trimmed)) return Math.round(Number(`${hours[1] ?? 0}.${hours[2] ?? 0}`) * 60)
  const parts = [...trimmed.matchAll(/(\d+)\s*([dhm])/gi)]
  if (parts.length === 0 || parts.map((part) => part[0]).join(' ').replace(/\s+/g, '') !== trimmed.replace(/\s+/g, '')) return undefined
  const factor = (unit: string | undefined) => (unit?.toLowerCase() === 'd' ? 480 : unit?.toLowerCase() === 'h' ? 60 : 1)
  return parts.reduce((sum, [, amount, unit]) => sum + Number(amount) * factor(unit), 0)
}

type Translate = (key: string) => string

function shown(date: Date, t: Translate, parts: Intl.DateTimeFormatOptions): string {
  return new Intl.DateTimeFormat(t('prj.locale'), parts).format(date)
}

export function dateTime(seconds: number, t: Translate): string {
  return shown(new Date(seconds * 1000), t, { day: 'numeric', month: 'short', year: 'numeric', hour: '2-digit', minute: '2-digit' })
}

export function dateOf(date: string, t: Translate): string {
  return shown(new Date(`${date}T00:00:00Z`), t, { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' })
}

export function shortDate(date: string, t: Translate): string {
  return shown(new Date(`${date}T00:00:00Z`), t, { day: 'numeric', month: 'short', timeZone: 'UTC' })
}

export function weekday(date: string, t: Translate): string {
  return shown(new Date(`${date}T00:00:00Z`), t, { weekday: 'short', day: 'numeric', timeZone: 'UTC' })
}

export function addDays(date: string, days: number): string {
  return dayOf(Date.parse(`${date}T00:00:00Z`) / 1000 + days * 86_400)
}

export function decimal(value: number, t: Translate): string {
  return Number.isInteger(value) ? String(value) : new Intl.NumberFormat(t('prj.locale'), { useGrouping: false }).format(value)
}

export function useText(): (key: string, values?: Record<string, string | number>) => string {
  const t = useT()
  const written = (value: string | number) => (typeof value === 'number' ? decimal(value, t) : value)
  return (key, values = {}) => Object.entries(values).reduce((text, [name, value]) => text.replaceAll(`{${name}}`, written(value)), t(key))
}

export function useAmount(): (count: number) => string {
  const text = useText()
  return (count) => new Intl.NumberFormat(text('prj.locale')).format(count)
}

export function usePlural(): (key: string, count: number, values?: Record<string, string | number>) => string {
  const text = useText()
  const amount = useAmount()
  return (key, count, values = {}) => text(`${key}.${count === 1 ? 'one' : 'other'}`, { ...values, n: amount(count) })
}

export function localDay(seconds = Date.now() / 1000): string {
  const at = new Date(seconds * 1000)
  return dayOf(seconds - at.getTimezoneOffset() * 60)
}

export function dayOf(seconds: number): string {
  return new Date(seconds * 1000).toISOString().slice(0, 10)
}

export function numberOf(text: string): number | null {
  return text.trim() === '' ? null : Number(text.replace(',', '.'))
}

export function usualType<T extends { name: string; level: number }>(types: T[]): T | undefined {
  const standard = types.filter((type) => type.level === 1)
  return types[0]?.level === 1 ? types[0] : (standard.find((type) => ['Task', 'Aufgabe'].includes(type.name)) ?? standard[0] ?? types[0])
}

export const EMPTY = '—'

export const assignable = <T extends { id: string }>(people: readonly T[], me: string): T[] => [...people.filter((person) => person.id === me), ...people.filter((person) => person.id !== me)]

export const may = (project: ProjectView, right: keyof Rights): boolean => project.role >= project.rights[right]

const NEAR_DAYS = 2
const PRESSING_DAYS = 7

export function isPressing({ dueDate, resolved }: Pick<IssueRow, 'dueDate' | 'resolved'>): boolean {
  return dueDate !== null && !resolved && dueDate <= localDay(Date.now() / 1000 + PRESSING_DAYS * DAY_SECONDS)
}

export function dueSignal({ dueDate, resolved }: Pick<IssueRow, 'dueDate' | 'resolved'>): { signal?: Signal } {
  if (dueDate === null || resolved) return {}
  const now = Date.now() / 1000
  if (dueDate < localDay(now)) return { signal: 'red' }
  return dueDate <= localDay(now + NEAR_DAYS * DAY_SECONDS) ? { signal: 'amber' } : {}
}

export const isWritable = (project: ProjectView): boolean => project.role >= ROLE.member && !project.archived

const MONDAY = '2026-01-05'

export const WEEK = [0, 1, 2, 3, 4, 5, 6]

export const nameOfDay = (day: number, t: Translate): string => new Intl.DateTimeFormat(t('prj.locale'), { weekday: 'long', timeZone: 'UTC' }).format(new Date(`${addDays(MONDAY, day)}T00:00:00Z`))
