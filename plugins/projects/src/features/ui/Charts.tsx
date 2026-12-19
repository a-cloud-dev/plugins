import { cn } from '@/ui/cn'
import type { Signal } from '@/ui/theme/signal'

const W = 720
const H = 260
const PAD = { left: 44, right: 16, top: 12, bottom: 28 }
const INNER = { w: W - PAD.left - PAD.right, h: H - PAD.top - PAD.bottom }

export type Series = { name: string; signal: Signal; values: number[]; dashed?: boolean }

type ChartProps = { labels: string[]; series: Series[]; area?: boolean }

const STROKE: Record<Signal, string> = { gray: 'stroke-signal-gray', amber: 'stroke-signal-amber', indigo: 'stroke-signal-indigo', green: 'stroke-signal-green', blue: 'stroke-signal-blue', red: 'stroke-signal-red', violet: 'stroke-signal-violet', orange: 'stroke-signal-orange', teal: 'stroke-signal-teal', pink: 'stroke-signal-pink' }
const FILL: Record<Signal, string> = { gray: 'fill-signal-gray', amber: 'fill-signal-amber', indigo: 'fill-signal-indigo', green: 'fill-signal-green', blue: 'fill-signal-blue', red: 'fill-signal-red', violet: 'fill-signal-violet', orange: 'fill-signal-orange', teal: 'fill-signal-teal', pink: 'fill-signal-pink' }
const SWATCH: Record<Signal, string> = { gray: 'bg-signal-gray', amber: 'bg-signal-amber', indigo: 'bg-signal-indigo', green: 'bg-signal-green', blue: 'bg-signal-blue', red: 'bg-signal-red', violet: 'bg-signal-violet', orange: 'bg-signal-orange', teal: 'bg-signal-teal', pink: 'bg-signal-pink' }

function ticks(max: number): number[] {
  const step = Math.max(1, Math.ceil(max / 4))
  return Array.from({ length: Math.ceil(max / step) + 1 }, (_unused, index) => index * step)
}

function Legend({ series }: { series: Series[] }) {
  return (
    <ul className="mb-2 flex flex-wrap gap-4">
      {series.map((entry) => (
        <li key={entry.name} className="flex items-center gap-1.5 text-xs text-muted-foreground">
          <span className={cn('size-2 rounded-sm', SWATCH[entry.signal])} />
          {entry.name}
        </li>
      ))}
    </ul>
  )
}

function Axes({ max, children }: { max: number; children: React.ReactNode }) {
  return (
    <svg viewBox={`0 0 ${W} ${H}`} width="100%" role="img" className="max-w-180 text-xs">
      {ticks(max).map((tick) => {
        const y = PAD.top + INNER.h - (tick / Math.max(max, 1)) * INNER.h
        return (
          <g key={tick}>
            <line x1={PAD.left} x2={W - PAD.right} y1={y} y2={y} className="stroke-border" />
            <text x={PAD.left - 8} y={y + 4} textAnchor="end" fontSize="11" className="fill-subtle">{tick}</text>
          </g>
        )
      })}
      {children}
    </svg>
  )
}

function Labels({ labels, at }: { labels: string[]; at: (index: number) => number }) {
  const every = Math.max(1, Math.ceil(labels.length / 8))
  return labels.map((label, index) => (index % every === 0 ? <text key={`${label}${index}`} x={at(index)} y={H - 8} textAnchor="middle" fontSize="11" className="fill-subtle">{label}</text> : null))
}

export function LineChart({ labels, series, area }: ChartProps) {
  const max = Math.max(1, ...series.flatMap((entry) => entry.values))
  const x = (index: number) => PAD.left + (labels.length <= 1 ? 0 : (index / (labels.length - 1)) * INNER.w)
  const point = (index: number, value: number) => `${x(index)},${PAD.top + INNER.h - (value / max) * INNER.h}`
  return (
    <div>
      <Legend series={series} />
      <Axes max={max}>
        <Labels labels={labels} at={x} />
        {series.map((entry) => {
          const line = entry.values.map((value, index) => point(index, value)).join(' ')
          const floor = `${PAD.left + INNER.w},${PAD.top + INNER.h} ${PAD.left},${PAD.top + INNER.h}`
          return (
            <g key={entry.name}>
              {area ? <polygon points={`${line} ${floor}`} className={cn(FILL[entry.signal], 'opacity-20')} /> : null}
              <polyline points={line} fill="none" strokeWidth="2" strokeDasharray={entry.dashed ? '6 4' : undefined} className={STROKE[entry.signal]} />
            </g>
          )
        })}
      </Axes>
    </div>
  )
}

export function BarChart({ labels, series }: ChartProps) {
  const max = Math.max(1, ...series.flatMap((entry) => entry.values))
  const group = INNER.w / Math.max(labels.length, 1)
  const bar = Math.min(28, (group * 0.7) / Math.max(series.length, 1))
  return (
    <div>
      <Legend series={series} />
      <Axes max={max}>
        <Labels labels={labels} at={(index) => PAD.left + index * group + group / 2} />
        {labels.map((label, index) =>
          series.map((entry, order) => {
            const height = ((entry.values[index] ?? 0) / max) * INNER.h
            return <rect key={`${label}${index}${entry.name}`} x={PAD.left + index * group + (group - bar * series.length) / 2 + order * bar} y={PAD.top + INNER.h - height} width={bar - 2} height={height} rx="2" className={FILL[entry.signal]} />
          }),
        )}
      </Axes>
    </div>
  )
}
