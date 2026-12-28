import type { ComponentProps } from '@a-cloud/ui'
import { issueAddress } from './address.ts'
import { minutesText, decimal } from './model.ts'
import type { Report } from './types.ts'

type Table = ComponentProps<'Table'>
export type Text = (key: string, values?: Record<string, string | number>) => string
type Part = { key: string; value: number; shown?: string }
type Line = { id: string; title: string; to?: string; parts: Part[] }

export type Kind = 'burndown' | 'burnup' | 'sprint' | 'velocity' | 'flow' | 'throughput' | 'cycle' | 'stays' | 'loads' | 'tracked' | 'epic' | 'version'

export const SCRUM_KINDS: readonly Kind[] = ['burndown', 'burnup', 'sprint', 'velocity']
export const KINDS: readonly Kind[] = ['flow', 'throughput', 'cycle', 'stays', 'loads', 'tracked', 'epic', 'version']
export const SPANNED: readonly Kind[] = ['flow', 'throughput', 'cycle', 'stays']

const DAY_SECONDS = 86_400
const HOUR_SECONDS = 3_600

export const rounded = (value: number): number => Math.round(value * 10) / 10

export function lasting(seconds: number, t: Text): string {
  return seconds >= DAY_SECONDS ? t('prj.report.inDays', { n: rounded(seconds / DAY_SECONDS) }) : t('prj.report.inHours', { n: rounded(seconds / HOUR_SECONDS) })
}

const minutes = (key: string, value: number | null): Part => ({ key, value: value ?? 0, shown: value === null || value === 0 ? '' : minutesText(value) })
const time = (key: string, value: number, t: Text): Part => ({ key, value, shown: lasting(value, t) })

function linesOf(kind: Kind, report: Report, project: string, t: Text): Line[] {
  const makers: Partial<Record<Kind, () => Line[]>> = {
    cycle: () => (report.cycle?.issues ?? []).map((issue) => ({ id: String(issue.id), title: `${issue.key}  ${issue.summary}`, to: issueAddress(project, issue.key), parts: [time('cycle', issue.cycle, t), time('lead', issue.lead, t)] })),
    loads: () => report.loads.map((load, index) => ({ id: String(index), title: load.name || t('prj.unassigned'), parts: [{ key: 'issues', value: load.issues }, { key: 'points', value: load.points }, minutes('remainingTime', load.minutes)] })),
    tracked: () => report.tracked.map((entry) => ({ id: String(entry.id), title: `${entry.key}  ${entry.summary}`, to: issueAddress(project, entry.key), parts: [minutes('spent', entry.spent), minutes('estimate', entry.estimate), minutes('remainingTime', entry.remaining)] })),
  }
  return makers[kind]?.() ?? []
}

export function tableOf(kind: Kind, report: Report, project: string, t: Text): Pick<Table, 'columns' | 'rows'> {
  const made = linesOf(kind, report, project, t)
  const isFilled = (at: number) => made.some((line) => line.parts[at]?.shown !== '')
  const lines = made.map((line) => ({ ...line, parts: line.parts.filter((_, at) => isFilled(at)) }))
  return {
    columns: [{ key: 'title', title: t(`prj.report.first.${kind}`), grow: true }, ...(lines[0]?.parts ?? []).map((part, index) => ({ key: part.key, title: t(`prj.report.col.${part.key}`), hideOnNarrow: index > 0, align: 'end' as const }))],
    rows: lines.map((line) => ({ id: line.id, cells: [line.title, ...line.parts.map((part) => part.shown ?? decimal(rounded(part.value), t))], ...(line.to ? { to: line.to as `/${string}` } : {}) })),
  }
}
