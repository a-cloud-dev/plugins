import { BarChart3, Database, Diff, Eraser, Eye, LineChart, Palette, TrendingUp } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { colourEntry } from '../../ui/look.tsx'
import { button, menu, type Control, type Tab } from '../../ui/ribbon.ts'
import { Tick } from '../../ui/Tick.tsx'
import type { Model } from '../model.ts'
import type { Spark } from '../types.ts'

const CHANGE = 'sparkline.change'
const COLOUR: Words = ['Sparkline colour', 'Sparklinefarbe']

const KINDS = [
  ['line', ['Line', 'Linie'], LineChart],
  ['column', ['Column', 'Säule'], BarChart3],
  ['winLoss', ['Win/loss', 'Gewinn/Verlust'], Diff],
] as const satisfies readonly (readonly [Spark['type'], Words, unknown])[]

const POINTS = [
  [
    ['high', ['High point', 'Höchstpunkt']],
    ['low', ['Low point', 'Tiefpunkt']],
    ['negative', ['Negative points', 'Negative Punkte']],
  ],
  [
    ['first', ['First point', 'Erster Punkt']],
    ['last', ['Last point', 'Letzter Punkt']],
    ['markers', ['Markers', 'Markierungen']],
  ],
] as const satisfies readonly (readonly (readonly [keyof Spark, Words])[])[]

export function sparklineTools(model: Model, spark: Spark): Tab {
  const point = (key: (typeof POINTS)[number][number][0], words: Words): Control => ({ kind: 'own', key, words, draw: () => <Tick words={words} on={spark[key]} onChange={(on) => model.run({ id: CHANGE, params: { [key]: on }, words })} /> })
  const shown = POINTS.map((column) => ({ stack: column.filter(([key]) => key !== 'markers' || spark.type === 'line').map(([key, words]) => point(key, words)) }))
  return {
    key: 'sparklineTools',
    words: ['Sparkline', 'Sparkline'],
    context: true,
    groups: [
      { key: 'data', words: ['Sparkline', 'Sparkline'], icon: TrendingUp, blocks: [{ big: button('ui.sparklineData', ['Edit data', 'Daten bearbeiten'], Database) }] },
      { key: 'type', words: ['Type', 'Typ'], icon: BarChart3, blocks: KINDS.map(([type, words, icon]) => ({ big: button(CHANGE, words, icon, { params: { type }, on: () => spark.type === type }) })) },
      { key: 'show', words: ['Show', 'Anzeigen'], icon: Eye, blocks: shown },
      { key: 'style', words: ['Style', 'Formatvorlage'], icon: Palette, blocks: [{ big: menu(CHANGE, COLOUR, Palette, [colourEntry(model, CHANGE, COLOUR, undefined, spark.color?.slice(1) ?? null, null)]) }] },
      {
        key: 'group',
        words: ['Group', 'Gruppieren'],
        icon: Eraser,
        blocks: [
          {
            big: menu('sparkline.clear', ['Clear', 'Löschen'], Eraser, [
              { id: 'sparkline.clear', words: ['Clear selected sparklines', 'Ausgewählte Sparklines löschen'] },
              { id: 'sparkline.clear', params: { group: true }, words: ['Clear selected sparkline groups', 'Ausgewählte Sparklinegruppen löschen'] },
            ]),
          },
        ],
      },
    ],
  }
}
