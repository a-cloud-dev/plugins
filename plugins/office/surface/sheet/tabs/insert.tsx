import { BarChart3, CheckSquare, Image, Link2, MessageSquarePlus, Omega, PanelTop, Shapes, Sigma, Smile, Table, TableProperties, TextCursorInput, Type, TrendingUp } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { button, menu, type Entry, type Tab } from '../../ui/ribbon.ts'
import { SignSheet } from '../../ui/SignSheet.tsx'
import { SymbolGrid } from '../../ui/SymbolGrid.tsx'
import { CHART_GROUPS } from '../charts.ts'
import { insertSign } from '../clipboard.ts'
import type { Model } from '../model.ts'

const SHAPES: readonly (readonly [string, Words])[] = [
  ['rectangle', ['Rectangle', 'Rechteck']],
  ['roundedRectangle', ['Rounded rectangle', 'Abgerundetes Rechteck']],
  ['ellipse', ['Ellipse', 'Ellipse']],
  ['triangle', ['Triangle', 'Dreieck']],
  ['line', ['Line', 'Linie']],
  ['arrow', ['Arrow', 'Pfeil']],
]

const SPARKS: readonly Entry[] = [
  { id: 'ui.sparkline', params: { type: 'line' }, words: ['Line…', 'Linie …'] },
  { id: 'ui.sparkline', params: { type: 'column' }, words: ['Column…', 'Säule …'] },
  { id: 'ui.sparkline', params: { type: 'winLoss' }, words: ['Win/loss…', 'Gewinn/Verlust …'] },
]

const ART = ['Classic', 'Midnight', 'Sunrise', 'Lagoon', 'Ember', 'Mint Outline', 'Ink Stamp', 'Orchid', 'Graphite', 'Lime Pop']

export const insert = (model: Model): Tab => ({
  key: 'insert',
  words: ['Insert', 'Einfügen'],
  groups: [
    {
      key: 'tables',
      words: ['Tables', 'Tabellen'],
      icon: Table,
      blocks: [
        { big: button('ui.pivotTable', ['PivotTable', 'PivotTable'], TableProperties) },
        { big: button('ui.table', ['Table', 'Tabelle'], Table) },
      ],
    },
    {
      key: 'illustrations',
      words: ['Illustrations', 'Illustrationen'],
      icon: Image,
      blocks: [
        { big: button('ui.picture', ['Pictures', 'Bilder'], Image) },
        { big: menu('insert.shape', ['Shapes', 'Formen'], Shapes, SHAPES.map(([kind, words]) => ({ id: 'insert.shape', params: { kind }, words }))) },
        { big: menu('ui.sign', ['Icons', 'Piktogramme'], Smile, [{ key: 'signs', draw: (close) => <SignSheet onChoose={(sign) => (close(), void insertSign(model.session, sign))} /> }]) },
      ],
    },
    {
      key: 'charts',
      words: ['Charts', 'Diagramme'],
      icon: BarChart3,
      blocks: [
        { big: button('insert.recommendedCharts', ['Recommended charts', 'Empfohlene Diagramme'], BarChart3) },
        ...[0, 3].map((from) => ({
          rows: [CHART_GROUPS.slice(from, from + 3).map(({ key, words, icon, kinds }) => ({ ...menu('insert.chart', words, icon, kinds.map(({ type, subtype, words: name, icon: face }) => ({ id: 'insert.chart', params: { type, ...(subtype ? { subtype } : {}) }, words: name, icon: face }))), key }))],
        })),
        { big: button('ui.pivotChart', ['PivotChart', 'PivotChart'], BarChart3) },
      ],
    },
    { key: 'sparklines', words: ['Sparklines', 'Sparklines'], icon: TrendingUp, blocks: [{ big: menu('insert.sparkline', ['Sparklines', 'Sparklines'], TrendingUp, SPARKS) }] },
    { key: 'filters', words: ['Filters', 'Filter'], icon: PanelTop, blocks: [{ big: button('ui.slicer', ['Slicer', 'Datenschnitt'], PanelTop) }] },
    { key: 'links', words: ['Links', 'Links'], icon: Link2, blocks: [{ big: button('ui.link', ['Link', 'Link'], Link2) }] },
    { key: 'comments', words: ['Comments', 'Kommentare'], icon: MessageSquarePlus, blocks: [{ big: button('ui.newComment', ['Comment', 'Kommentar'], MessageSquarePlus) }] },
    {
      key: 'text',
      words: ['Text', 'Text'],
      icon: Type,
      blocks: [
        { big: button('insert.textBox', ['Text box', 'Textfeld'], TextCursorInput) },
        { stack: [button('ui.headerFooter', ['Header and footer', 'Kopf- und Fußzeile'], PanelTop), menu('insert.wordArt', ['WordArt', 'WordArt'], Type, ART.map((style) => ({ id: 'insert.wordArt', params: { style }, words: [style, style] }))), button('insert.checkbox', ['Checkbox', 'Kontrollkästchen'], CheckSquare)] },
      ],
    },
    {
      key: 'symbols',
      words: ['Symbols', 'Symbole'],
      icon: Omega,
      blocks: [{ stack: [button('ui.equation', ['Equation', 'Formel'], Sigma, { params: { fresh: true } }), menu('', ['Symbol', 'Symbol'], Omega, [{ key: 'symbols', draw: (close) => <SymbolGrid onChoose={(char) => (close(), symbol(model, char))} /> }])] }],
    },
  ],
})

function symbol(model: Model, char: string): void {
  const { now } = model.editing
  if (now) model.editing.put(char, ...now.caret)
  else model.run({ id: 'insert.symbol', params: { char }, words: ['Symbol', 'Symbol'] })
}

