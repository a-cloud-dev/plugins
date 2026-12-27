import { AreaChart, BarChart3, BarChartHorizontal, ChartNoAxesCombined, ChartScatter, Donut, Filter, LineChart, PieChart, Radar, Rows3, SquareStack, Sun, CandlestickChart, type LucideIcon } from 'lucide-react'
import type { Words } from '../core/words.ts'

export type ChartKind = { type: string; subtype?: string; words: Words; icon: LucideIcon }

const kind = (type: string, words: Words, icon: LucideIcon, subtype?: string): ChartKind => ({ type, words, icon, ...(subtype ? { subtype } : {}) })

export const CHART_GROUPS: readonly { key: string; words: Words; icon: LucideIcon; kinds: readonly ChartKind[] }[] = [
  {
    key: 'column',
    words: ['Column or bar', 'Säulen- oder Balkendiagramm'],
    icon: BarChart3,
    kinds: [
      kind('column', ['Clustered column', 'Gruppierte Säulen'], BarChart3, 'clustered'),
      kind('column', ['Stacked column', 'Gestapelte Säulen'], BarChart3, 'stacked'),
      kind('column', ['100% stacked column', 'Gestapelte Säulen (100 %)'], BarChart3, 'stacked100'),
      kind('bar', ['Clustered bar', 'Gruppierte Balken'], BarChartHorizontal, 'clustered'),
      kind('bar', ['Stacked bar', 'Gestapelte Balken'], BarChartHorizontal, 'stacked'),
      kind('bar', ['100% stacked bar', 'Gestapelte Balken (100 %)'], BarChartHorizontal, 'stacked100'),
    ],
  },
  {
    key: 'line',
    words: ['Line or area', 'Linien- oder Flächendiagramm'],
    icon: LineChart,
    kinds: [
      kind('line', ['Line', 'Linie'], LineChart),
      kind('line', ['Line with markers', 'Linie mit Datenpunkten'], LineChart, 'markers'),
      kind('line', ['Stacked line', 'Gestapelte Linie'], LineChart, 'stacked'),
      kind('area', ['Area', 'Fläche'], AreaChart),
      kind('area', ['Stacked area', 'Gestapelte Fläche'], AreaChart, 'stacked'),
    ],
  },
  { key: 'pie', words: ['Pie or doughnut', 'Kreis- oder Ringdiagramm'], icon: PieChart, kinds: [kind('pie', ['Pie', 'Kreis'], PieChart), kind('doughnut', ['Doughnut', 'Ring'], Donut)] },
  {
    key: 'statistic',
    words: ['Statistic', 'Statistikdiagramm'],
    icon: ChartNoAxesCombined,
    kinds: [kind('histogram', ['Histogram', 'Histogramm'], BarChart3), kind('pareto', ['Pareto', 'Pareto'], ChartNoAxesCombined), kind('boxWhisker', ['Box and whisker', 'Kastengrafik'], CandlestickChart)],
  },
  { key: 'scatter', words: ['Scatter or bubble', 'Punkt- (XY-) oder Blasendiagramm'], icon: ChartScatter, kinds: [kind('scatter', ['Scatter', 'Punkte'], ChartScatter), kind('bubble', ['Bubble', 'Blasen'], ChartScatter)] },
  {
    key: 'more',
    words: ['Hierarchy, waterfall and others', 'Hierarchie, Wasserfall und andere'],
    icon: SquareStack,
    kinds: [
      kind('treemap', ['Treemap', 'Treemap'], SquareStack),
      kind('sunburst', ['Sunburst', 'Sunburst'], Sun),
      kind('waterfall', ['Waterfall', 'Wasserfall'], Rows3),
      kind('funnel', ['Funnel', 'Trichter'], Filter),
      kind('radar', ['Radar', 'Netz'], Radar),
      kind('combo', ['Combo', 'Kombi'], ChartNoAxesCombined),
    ],
  },
]

export const CHART_KINDS: readonly ChartKind[] = CHART_GROUPS.flatMap(({ kinds }) => kinds)
