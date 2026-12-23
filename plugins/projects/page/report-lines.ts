import type { ComponentProps, Mark } from '@a-cloud/ui'
import { issueAddress } from './address.ts'
import { dateOf, dayOf, minutesText } from './model.ts'
import type { Report } from './types.ts'

type Table = ComponentProps<'Table'>
type Text = (key: string, values?: Record<string, string | number>) => string
type Part = { key: string; value: number; shown?: string }
type Line = { id: string; title: string; to?: string; parts: Part[] }

export type Kind = 'burndown' | 'burnup' | 'sprint' | 'velocity' | 'flow' | 'throughput' | 'cycle' | 'stays' | 'loads' | 'tracked' | 'epic' | 'version'

export const SCRUM_KINDS: readonly Kind[] = ['burndown', 'burnup', 'sprint', 'velocity']
export const KINDS: readonly Kind[] = ['flow', 'throughput', 'cycle', 'stays', 'loads', 'tracked', 'epic', 'version']
export const SPANNED: readonly Kind[] = ['flow', 'throughput', 'cycle', 'stays']

const MOST_LINES = 31
const DAY_SECONDS = 86_400
const HOUR_SECONDS = 3_600

export const rounded = (value: number): number => Math.round(value * 10) / 10

function thinned<T>(points: T[]): T[] {
  const every = Math.ceil(points.length / MOST_LINES)
  return points.filter((_, index) => (points.length - 1 - index) % every === 0)
}

export function lasting(seconds: number, t: Text): string {
  return seconds >= DAY_SECONDS ? t('prj.report.inDays', { n: rounded(seconds / DAY_SECONDS) }) : t('prj.report.inHours', { n: rounded(seconds / HOUR_SECONDS) })
}

const day = (at: number, t: Text) => ({ id: String(at), title: dateOf(dayOf(at), t) })
const minutes = (key: string, value: number | null): Part => ({ key, value: value ?? 0, shown: value === null || value === 0 ? '' : minutesText(value) })
const time = (key: string, value: number, t: Text): Part => ({ key, value, shown: lasting(value, t) })

function linesOf(kind: Kind, report: Report, project: string, t: Text): Line[] {
  const makers: Partial<Record<Kind, () => Line[]>> = {
    burndown: () => thinned(report.burndown).map((point) => ({ ...day(point.at, t), parts: [{ key: 'remaining', value: point.remaining }, { key: 'ideal', value: point.ideal }] })),
    burnup: () => thinned(report.burndown).map((point) => ({ ...day(point.at, t), parts: [{ key: 'done', value: point.done }, { key: 'scope', value: point.scope }] })),
    velocity: () => report.velocity.map((bar, index) => ({ id: String(index), title: bar.sprint, parts: [{ key: 'committed', value: bar.committed }, { key: 'completed', value: bar.completed }] })),
    flow: () => thinned(report.flow).map((point) => ({ ...day(point.at, t), parts: [{ key: 'todo', value: point.todo }, { key: 'progress', value: point.progress }, { key: 'done', value: point.done }] })),
    throughput: () =>
      report.throughput
        .filter((point) => point.created + point.resolved > 0)
        .slice(-MOST_LINES)
        .map((point) => ({ ...day(point.at, t), parts: [{ key: 'created', value: point.created }, { key: 'resolved', value: point.resolved }] })),
    cycle: () => (report.cycle?.issues ?? []).map((issue) => ({ id: String(issue.id), title: `${issue.key}  ${issue.summary}`, to: issueAddress(project, issue.key), parts: [time('cycle', issue.cycle, t), time('lead', issue.lead, t)] })),
    stays: () => report.stays.map((stay, index) => ({ id: String(index), title: stay.status, parts: [time('average', stay.average, t), { key: 'issues', value: stay.issues }] })),
    loads: () => report.loads.map((load, index) => ({ id: String(index), title: load.name || t('prj.unassigned'), parts: [{ key: 'issues', value: load.issues }, { key: 'points', value: load.points }, minutes('remainingTime', load.minutes)] })),
    tracked: () => report.tracked.map((entry) => ({ id: String(entry.id), title: `${entry.key}  ${entry.summary}`, to: issueAddress(project, entry.key), parts: [minutes('spent', entry.spent), minutes('estimate', entry.estimate), minutes('remainingTime', entry.remaining)] })),
  }
  return makers[kind]?.() ?? []
}

export function tableOf(kind: Kind, report: Report, project: string, t: Text): Pick<Table, 'columns' | 'rows'> {
  const lines = linesOf(kind, report, project, t)
  const peaks = new Map<string, number>()
  for (const part of lines.flatMap((line) => line.parts)) peaks.set(part.key, Math.max(peaks.get(part.key) ?? 0, part.value))
  const together = kind === 'burndown' || kind === 'burnup' || kind === 'velocity' ? Math.max(...peaks.values()) : undefined
  const cell = (part: Part): string | Mark[] => {
    if (part.shown !== undefined) return part.shown
    const text = String(rounded(part.value))
    const peak = together ?? peaks.get(part.key) ?? 0
    return [{ kind: 'progress', value: peak === 0 ? 0 : Math.min(1, Math.max(0, part.value / peak)), label: text }, { kind: 'text', text }]
  }
  return {
    columns: [{ key: 'title', title: t(`prj.report.first.${kind}`), grow: true }, ...(lines[0]?.parts ?? []).map((part, index) => ({ key: part.key, title: t(`prj.report.col.${part.key}`), hideOnNarrow: index > 0, ...(part.shown === undefined ? {} : { align: 'end' as const }) }))],
    rows: lines.map((line) => ({ id: line.id, cells: [line.title, ...line.parts.map(cell)], ...(line.to ? { to: line.to as `/${string}` } : {}) })),
  }
}
