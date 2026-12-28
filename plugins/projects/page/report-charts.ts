import type { ComponentProps, Signal } from '@a-cloud/ui'
import { DAY_SECONDS, dayOf, localDay } from './model.ts'
import { rounded, type Kind, type Text } from './report-lines.ts'
import type { Report, Step } from './types.ts'

type ChartProps = ComponentProps<'Chart'>
type Values = (number | null)[]

const LONG_SPAN = 31
const WEEK = 7
const MOST_PEOPLE = 20
const FEWEST_AROUND = 2

const some = (value: number | null): number | null => (value === null ? null : rounded(value))
const mean = (values: number[]): number => (values.length === 0 ? 0 : values.reduce((sum, value) => sum + value, 0) / values.length)
const inDays = (seconds: number): number => Math.round((seconds / DAY_SECONDS) * 100) / 100

export function rolling(values: number[]): number[] {
  const around = Math.max(FEWEST_AROUND, Math.round(values.length / 10))
  return values.map((_, at) => Math.round(mean(values.slice(Math.max(0, at - around), at + around + 1)) * 100) / 100)
}

export function weekly<P extends { at: number; created: number; resolved: number }>(points: P[]): { at: number; created: number; resolved: number }[] {
  if (points.length <= LONG_SPAN) return points
  const weeks: { at: number; created: number; resolved: number }[] = []
  points.forEach((point, index) => {
    const start = (points.length - index) % WEEK === 0 || index === 0
    if (start) weeks.push({ at: point.at, created: 0, resolved: 0 })
    const week = weeks.at(-1)!
    week.created += point.created
    week.resolved += point.resolved
  })
  return weeks
}

export function begun(flow: Report['flow']): Report['flow'] {
  const first = flow.findIndex((point) => point.todo + point.progress + point.done > 0)
  return first === -1 ? [] : flow.slice(Math.max(0, first - 1))
}

const of = <P,>(points: P[], pick: (point: P) => number | null): Values => points.map((point) => some(pick(point)))

function daysOf(t: Text) {
  const today = localDay()
  return (values: string[], notes = values.map((day) => (day === today ? t('prj.report.today') : ''))) => ({ kind: 'days' as const, label: t('prj.report.day'), values, notes })
}

const FEWEST_FOR_A_LINE = 2

function shapeOf(points: Report['burndown']): Pick<ChartProps, 'kind' | 'curve'> {
  const known = points.filter((point) => point.remaining !== null).length
  return known < FEWEST_FOR_A_LINE ? { kind: 'bar' } : { kind: 'line', curve: 'step' }
}

export function burndownOf(points: Report['burndown'], t: Text): ChartProps {
  const remaining = { id: 'remaining', label: t('prj.report.col.remaining'), signal: 'blue' as const, values: of(points, (point) => point.remaining) }
  return { label: t('prj.report.burndown'), ...shapeOf(points), x: daysOf(t)(points.map(({ at }) => dayOf(at))), series: [remaining], target: { label: t('prj.report.col.ideal'), values: of(points, (point) => point.ideal) } }
}

export function stepsOf(steps: Step[], t: Text): ChartProps {
  const series = [
    { id: 'done', label: t('prj.report.stepDone'), signal: 'green' as const, values: of(steps, (step) => step.done) },
    { id: 'remaining', label: t('prj.report.stepLeft'), signal: 'blue' as const, values: of(steps, (step) => step.remaining) },
  ]
  const notes = steps.map((step) => (step.added > 0 ? t('prj.report.stepAdded', { n: rounded(step.added) }) : ''))
  return { label: t('prj.report.steps'), kind: 'bar', stacked: true, x: { kind: 'words', label: t('prj.field.sprint'), values: steps.map((step) => step.name), notes }, series }
}

export function chartOf(kind: Kind, report: Report, t: Text): ChartProps | null {
  const label = t(`prj.report.${kind}`)
  const col = (id: string) => t(`prj.report.col.${id}`)
  const line = (id: string, signal: Signal, values: Values) => ({ id, label: col(id), signal, values })
  const days = daysOf(t)
  const words = (id: string, values: string[], notes?: string[]) => ({ kind: 'words' as const, label: t(`prj.report.first.${id}`), values, ...(notes ? { notes } : {}) })
  const makers: Partial<Record<Kind, () => ChartProps>> = {
    burndown: () => burndownOf(report.burndown, t),
    burnup: () => ({ label, ...shapeOf(report.burndown), x: days(report.burndown.map(({ at }) => dayOf(at))), series: [line('done', 'green', of(report.burndown, (point) => point.done)), line('scope', 'blue', of(report.burndown, (point) => point.scope))] }),
    velocity: () => ({ label, kind: 'bar', x: words('velocity', report.velocity.map((bar) => bar.sprint)), series: [line('committed', 'gray', report.velocity.map((bar) => some(bar.committed))), line('completed', 'green', report.velocity.map((bar) => some(bar.completed)))], average: { label: t('prj.report.averageDone'), value: rounded(mean(report.velocity.map((bar) => bar.completed))) } }),
    flow: () => {
      const points = begun(report.flow)
      return { label, kind: 'area', stacked: true, x: days(points.map(({ at }) => dayOf(at))), series: [line('done', 'green', of(points, (point) => point.done)), line('progress', 'amber', of(points, (point) => point.progress)), line('todo', 'gray', of(points, (point) => point.todo))] }
    },
    throughput: () => {
      const points = weekly(report.throughput)
      return { label, kind: 'bar', x: days(points.map(({ at }) => dayOf(at)), points === report.throughput ? undefined : points.map(() => t('prj.report.week'))), series: [line('created', 'amber', of(points, (point) => point.created)), line('resolved', 'green', of(points, (point) => point.resolved))] }
    },
    cycle: () => {
      const issues = [...(report.cycle?.issues ?? [])].reverse()
      const values = issues.map((issue) => inDays(issue.cycle))
      return { label, kind: 'points', x: days(issues.map(({ at }) => localDay(at)), issues.map((issue) => `${issue.key} ${issue.summary}`.slice(0, 200))), series: [{ id: 'cycle', label: t('prj.report.cycleDays'), signal: 'blue', values }], target: { label: t('prj.report.rolling'), values: rolling(values) }, average: { label: col('average'), value: inDays(report.cycle?.average ?? 0) } }
    },
    stays: () => ({ label, kind: 'bar', x: words('stays', report.stays.map((stay) => stay.status), report.stays.map((stay) => `${stay.issues} ${col('issues')}`)), series: [{ id: 'average', label: t('prj.report.averageDays'), signal: 'indigo', values: report.stays.map((stay) => inDays(stay.average)) }] }),
    loads: () => {
      const loads = report.loads.slice(0, MOST_PEOPLE)
      return { label, kind: 'bar', x: words('loads', loads.map((load) => load.name || t('prj.unassigned'))), series: [line('issues', 'blue', loads.map((load) => load.issues)), line('points', 'violet', loads.map((load) => some(load.points)))] }
    },
  }
  const made = makers[kind]?.()
  return made && made.x.values.length > 0 ? made : null
}
