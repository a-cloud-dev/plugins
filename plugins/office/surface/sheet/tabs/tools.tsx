import { BarChart3, Database, Eraser, Expand, Eye, Layers, LayoutTemplate, ListX, Minimize2, Move, PaintBucket, Palette, Plus, RefreshCw, Rows3, Shapes, Sigma, Subtitles, Table, TableProperties, Tag, Trash2, Type, Undo2, type LucideIcon } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { colourEntry } from '../../ui/look.tsx'
import { NameBox } from '../../ui/NameBox.tsx'
import { button, menu, type Control, type Entry, type Group, type Tab } from '../../ui/ribbon.ts'
import { Tick } from '../../ui/Tick.tsx'
import { CHART_KINDS } from '../charts.ts'
import { TableLooks } from '../grids/Looks.tsx'
import type { Model } from '../model.ts'
import type { Pivot, Table as Held } from '../types.ts'
import { arrange } from './page.tsx'

const tick = (model: Model, id: string, words: Words, on: boolean): Control => ({ kind: 'own', key: id, words, draw: () => <Tick words={words} on={on} onChange={(value) => model.run({ id, params: { on: value }, words })} /> })

const NAME: Words = ['Table name', 'Tabellenname']
const tableName = (model: Model, table: Held): Control => ({ kind: 'own', key: 'name', words: NAME, draw: () => <NameBox key={table.name} words={NAME} value={table.name} id="table.rename" onChoose={(name) => model.run({ id: 'table.rename', params: { name }, words: NAME })} /> })

export const tableTools = (model: Model, table: Held): Tab => ({
  key: 'tableTools',
  words: ['Table Design', 'Tabellenentwurf'],
  context: true,
  groups: [
    { key: 'properties', words: ['Properties', 'Eigenschaften'], icon: Tag, blocks: [{ stack: [tableName(model, table), button('ui.tableSize', ['Resize table', 'Tabellengröße ändern'], Expand)] }] },
    {
      key: 'tools',
      words: ['Tools', 'Tools'],
      icon: Table,
      blocks: [
        { stack: [button('ui.pivotTable', ['Summarise with PivotTable', 'Mit PivotTable zusammenfassen'], TableProperties), button('ui.removeDuplicates', ['Remove duplicates', 'Duplikate entfernen'], ListX), button('table.convertToRange', ['Convert to range', 'In Bereich konvertieren'], Undo2)] },
      ],
    },
    {
      key: 'options',
      words: ['Table style options', 'Optionen für Tabellenformat'],
      icon: Rows3,
      blocks: [
        { stack: [tick(model, 'table.headerRow', ['Header row', 'Kopfzeile'], table.headerRow), tick(model, 'table.totalRow', ['Total row', 'Ergebniszeile'], table.totalRow), tick(model, 'table.bandedRows', ['Banded rows', 'Gebänderte Zeilen'], table.bandedRows)] },
        { stack: [tick(model, 'table.firstColumn', ['First column', 'Erste Spalte'], table.firstColumn), tick(model, 'table.lastColumn', ['Last column', 'Letzte Spalte'], table.lastColumn), tick(model, 'table.bandedColumns', ['Banded columns', 'Gebänderte Spalten'], table.bandedColumns)] },
      ],
    },
    { key: 'styles', words: ['Table styles', 'Tabellenformate'], icon: Palette, blocks: [{ big: menu('table.style', ['Styles', 'Schnellformat\u00ADvorlagen'], Palette, [{ key: 'looks', draw: (close) => <TableLooks prefix="Table" value={table.style} onChoose={(style) => (close(), model.run({ id: 'table.style', params: { style }, words: ['Styles', 'Formate'] }))} /> }]) }] },
  ],
})

const element = (name: string, words: Words, more: object = {}): Entry => ({ id: 'chart.addElement', params: { element: name, on: true, ...more }, words })

const PALETTES: readonly (readonly [string, Words])[] = [
  ['colorful', ['Colourful', 'Farbig']],
  ['monochrome', ['Monochrome', 'Monochrom']],
  ...[1, 2, 3, 4, 5, 6].map((at) => [`accent${at}`, [`Accent ${at}`, `Akzent ${at}`]] as const),
]

const removal = ({ state }: Model): Group => ({ key: 'delete', words: ['Delete', 'Löschen'], icon: Trash2, blocks: [{ big: button('object.delete', ['Delete', 'Löschen'], Trash2, { params: { ...state.chosen } }) }] })
const ADJUST: Group = { key: 'adjust', words: ['Adjust', 'Anpassen'], icon: Minimize2, blocks: [{ big: button('ui.compress', ['Compress pictures', 'Bilder komprimieren'], Minimize2) }] }
const described: Group = { key: 'accessibility', words: ['Accessibility', 'Barrierefreiheit'], icon: Subtitles, blocks: [{ big: button('ui.altText', ['Alt text', 'Alternativtext'], Subtitles) }] }
const size: Group = { key: 'size', words: ['Size', 'Größe'], icon: Expand, blocks: [{ big: button('ui.objectSize', ['Size and properties', 'Größe und Eigenschaften'], Expand) }] }

export function chartTools(model: Model): Tab {
  const chart = model.state.chosen?.id
  return {
    key: 'chartTools',
    words: ['Chart Design', 'Diagrammentwurf'],
    context: true,
    groups: [
      {
        key: 'layouts',
        words: ['Chart layouts', 'Diagrammlayouts'],
        icon: LayoutTemplate,
        blocks: [
          {
            big: menu('chart.addElement', ['Add element', 'Element hinzufügen'], Plus, [
              { id: 'ui.chartTitles', words: ['Titles and legend', 'Titel und Legende'] },
              { heading: ['Data labels', 'Datenbeschriftungen'] },
              element('dataLabels', ['Show', 'Anzeigen']),
              element('dataLabels', ['None', 'Keine'], { on: false }),
              { heading: ['Data table', 'Datentabelle'] },
              element('dataTable', ['Show', 'Anzeigen']),
              element('dataTable', ['None', 'Keine'], { on: false }),
              { heading: ['Gridlines', 'Gitternetzlinien'] },
              element('gridlines', ['Show', 'Anzeigen']),
              element('gridlines', ['None', 'Keine'], { on: false }),
              { heading: ['Trendline', 'Trendlinie'] },
              element('trendline', ['Linear', 'Linear'], { type: 'linear' }),
              element('trendline', ['Exponential', 'Exponentiell'], { type: 'exponential' }),
              element('trendline', ['Moving average', 'Gleitender Durchschnitt'], { type: 'movingAverage' }),
              element('trendline', ['None', 'Keine'], { on: false }),
            ]),
          },
          { big: menu('chart.quickLayout', ['Quick layout', 'Schnelllayout'], LayoutTemplate, [1, 2, 3, 4, 5, 6].map((layout) => ({ id: 'chart.quickLayout', params: { chart, layout }, words: [`Layout ${layout}`, `Layout ${layout}`] }))) },
        ],
      },
      { key: 'styles', words: ['Chart styles', 'Diagrammformat'], icon: Palette, blocks: [{ big: menu('chart.changeColors', ['Change colours', 'Farben ändern'], Palette, PALETTES.map(([palette, words]) => ({ id: 'chart.changeColors', params: { chart, palette }, words }))) }] },
      { key: 'data', words: ['Data', 'Daten'], icon: Database, blocks: [{ big: button('chart.switchRowColumn', ['Switch row and column', 'Zeile/Spalte tauschen'], Undo2, { params: { chart } }) }, { big: button('ui.chartData', ['Select data', 'Daten auswählen'], Database) }] },
      { key: 'type', words: ['Type', 'Typ'], icon: BarChart3, blocks: [{ big: menu('chart.changeType', ['Change chart type', 'Diagrammtyp ändern'], BarChart3, CHART_KINDS.map(({ type, subtype, words, icon }) => ({ id: 'chart.changeType', params: { chart, type, ...(subtype ? { subtype } : {}) }, words, icon }))) }] },
      { key: 'move', words: ['Location', 'Ort'], icon: Move, blocks: [{ big: button('ui.moveChart', ['Move chart', 'Diagramm verschieben'], Move) }] },
      described,
      arrange(model),
      size,
      removal(model),
    ],
  }
}

export function objectTools(model: Model): Tab {
  const { chosen, window } = model.state
  const thing = window?.objects.find(({ kind, id }) => kind === chosen?.kind && id === chosen.id)
  const shape = chosen?.kind === 'shape'
  const equation = thing?.shape === 'Equation'
  const own = { run: (action: { id: string; params?: Record<string, unknown>; words: Words }) => model.run({ ...action, params: { kind: 'shape', id: chosen?.id, color: action.params?.color } }) }
  const looks: Group = {
    key: 'looks',
    words: ['Shape styles', 'Formenarten'],
    icon: Shapes,
    blocks: [
      {
        stack: [
          ...(equation ? [] : [menu('chart.shapeFill', ['Fill', 'Fülleffekt'], PaintBucket, [colourEntry(own, 'chart.shapeFill', ['Fill', 'Fülleffekt'], undefined, thing?.fill?.slice(1).toUpperCase() ?? null, null)])]),
          menu('chart.shapeOutline', equation ? ['Colour', 'Farbe'] : ['Outline', 'Formkontur'], Shapes, [colourEntry(own, 'chart.shapeOutline', equation ? ['Colour', 'Farbe'] : ['Outline', 'Formkontur'], undefined, thing?.line?.slice(1).toUpperCase() ?? null, null)]),
          equation ? button('ui.equation', ['Edit equation', 'Formel bearbeiten'], Sigma) : button('ui.shapeText', ['Edit text', 'Text bearbeiten'], Type),
        ],
      },
    ],
  }
  return { key: 'objectTools', words: equation ? ['Equation', 'Formel'] : shape ? ['Shape Format', 'Formformat'] : ['Picture Format', 'Bildformat'], context: true, groups: [...(chosen?.kind === 'image' ? [ADJUST] : []), ...(shape && thing?.shape !== 'WordArt' ? [looks] : []), ...(equation ? [] : [described]), arrange(model), size, removal(model)] }
}

type Choice = readonly [value: string, words: Words]

const SUBTOTALS: readonly Choice[] = [
  ['none', ['None', 'Keine']],
  ['top', ['Above the group', 'Oben in der Gruppe']],
  ['bottom', ['Below the group', 'Unten in der Gruppe']],
]
const GRAND_TOTALS: readonly Choice[] = [
  ['on', ['Rows and columns', 'Zeilen und Spalten']],
  ['off', ['None', 'Keine']],
  ['rows', ['Rows only', 'Nur Zeilen']],
  ['columns', ['Columns only', 'Nur Spalten']],
]
const LAYOUTS: readonly Choice[] = [
  ['compact', ['Compact', 'Kurzformat']],
  ['outline', ['Outline', 'Gliederungsformat']],
  ['tabular', ['Tabular', 'Tabellenformat']],
]
const choices = (id: string, param: string, words: Words, icon: LucideIcon, all: readonly Choice[], now: string): Control =>
  menu(id, words, icon, all.map(([value, each]) => ({ id, params: { [param]: value }, words: each, on: () => value === now })))

export const pivotTools = (model: Model, pivot: Pivot): Tab => ({
  key: 'pivotTools',
  words: ['PivotTable', 'PivotTable'],
  context: true,
  groups: [
    { key: 'fields', words: ['Show', 'Einblenden'], icon: Eye, blocks: [{ big: button('ui.pivot', ['Field list', 'Feldliste'], TableProperties, { on: () => model.frame.pane === 'pivot' }) }] },
    { key: 'data', words: ['Data', 'Daten'], icon: RefreshCw, blocks: [{ big: button('pivot.refresh', ['Refresh', 'Aktualisieren'], RefreshCw) }, { stack: [button('ui.pivotSource', ['Change source', 'Datenquelle ändern'], Database), button('pivot.showDetails', ['Show details', 'Details anzeigen'], Eye), button('ui.pivotChart', ['PivotChart', 'PivotChart'], BarChart3)] }] },
    {
      key: 'layout',
      words: ['Layout', 'Layout'],
      icon: Layers,
      blocks: [
        {
          stack: [
            choices('pivot.subtotals', 'mode', ['Subtotals', 'Teilergebnisse'], Sigma, SUBTOTALS, pivot.subtotals),
            choices('pivot.grandTotals', 'mode', ['Grand totals', 'Gesamtergebnisse'], Sigma, GRAND_TOTALS, pivot.grandTotals),
            choices('pivot.reportLayout', 'layout', ['Report layout', 'Berichtslayout'], Layers, LAYOUTS, pivot.layout),
          ],
        },
        { big: menu('pivot.style', ['Styles', 'Formate'], Palette, [{ key: 'looks', draw: (close) => <TableLooks prefix="Pivot" value={pivot.style} onChoose={(style) => (close(), model.run({ id: 'pivot.style', params: { style }, words: ['Styles', 'Formate'] }))} /> }]) },
        { big: button('pivot.delete', ['Delete', 'Löschen'], Eraser) },
      ],
    },
  ],
})
