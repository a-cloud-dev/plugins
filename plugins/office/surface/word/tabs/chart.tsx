import { ArrowUpDown, ChartColumn, ChartNoAxesColumn, FileSpreadsheet, Plus, Type } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { swapped } from '../../ui/chartData.tsx'
import { button, menu, type Entry, type Tab } from '../../ui/ribbon.ts'
import { Typed } from '../../ui/Typed.tsx'
import type { Model } from '../model.ts'
import type { Chart } from '../session.ts'

export const CHARTS: readonly (readonly [string, Words])[] = [
  ['column', ['Column', 'Säule']],
  ['columnStacked', ['Stacked column', 'Gestapelte Säule']],
  ['bar', ['Bar', 'Balken']],
  ['barStacked', ['Stacked bar', 'Gestapelter Balken']],
  ['line', ['Line', 'Linie']],
  ['area', ['Area', 'Fläche']],
  ['pie', ['Pie', 'Kreis']],
  ['doughnut', ['Doughnut', 'Ring']],
  ['scatter', ['Scatter', 'Punkt']],
]

const LEGENDS: readonly (readonly [string, Words])[] = [
  ['none', ['None', 'Keine']],
  ['right', ['Right', 'Rechts']],
  ['top', ['Top', 'Oben']],
  ['left', ['Left', 'Links']],
  ['bottom', ['Bottom', 'Unten']],
]

export const chartTools = (model: Model, chart: Chart): Tab => {
  const elements: readonly Entry[] = [
    { heading: ['Legend', 'Legende'] },
    ...LEGENDS.map(([pos, words]) => ({ id: 'chart.legend', params: { pos }, words, on: () => (chart.legend ?? 'none') === pos })),
    { line: true },
    { id: 'chart.dataLabels', params: { on: !chart.dataLabels }, words: ['Data labels', 'Datenbeschriftungen'], on: () => chart.dataLabels },
  ]
  return {
    key: 'chartTools',
    words: ['Chart design', 'Diagrammentwurf'],
    context: true,
    groups: [
      { key: 'layouts', words: ['Chart layouts', 'Diagrammlayouts'], icon: ChartColumn, blocks: [{ big: menu('', ['Add chart element', 'Diagrammelement hinzufügen'], Plus, elements) }] },
      {
        key: 'title',
        words: ['Labels', 'Beschriftungen'],
        icon: Type,
        blocks: [{ wide: { kind: 'own', key: 'title', words: ['Title', 'Titel'], draw: () => <Typed words={['Title', 'Titel']} value={chart.title ?? ''} readOnly={false} onChoose={(text) => model.session.run('chart.title', { text: text.trim() || null })} /> } }],
      },
      {
        key: 'data',
        words: ['Data', 'Daten'],
        icon: FileSpreadsheet,
        blocks: [
          { big: button('ui.chartData', ['Edit data', 'Daten bearbeiten'], FileSpreadsheet) },
          { big: button('chart.editData', ['Switch row and column', 'Zeile und Spalte tauschen'], ArrowUpDown, { params: { data: swapped(chart) } }) },
        ],
      },
      { key: 'type', words: ['Type', 'Typ'], icon: ChartNoAxesColumn, blocks: [{ big: menu('', ['Change chart type', 'Diagrammtyp ändern'], ChartNoAxesColumn, CHARTS.map(([type, words]) => ({ id: 'chart.type', params: { type }, words, on: () => chart.type === type }))) }] },
    ],
  }
}
