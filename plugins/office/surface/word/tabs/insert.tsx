import { chartStart, diagramStart, german, yourText } from '../../core/samples.ts'
import { BookImage, Bookmark, Calendar, Captions, File, FileMinus2, Hash, Heading, Image, Link2, List, MessageSquarePlus, Minus, Omega, PanelBottom, PanelTop, Shapes, Sigma, SeparatorHorizontal, Smile, Square, Table, Type, Unlink, Workflow, ChartColumn, WholeWord } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { button, menu, type Entry, type Group, type Tab } from '../../ui/ribbon.ts'
import { SignSheet } from '../../ui/SignSheet.tsx'
import { SymbolGrid } from '../../ui/SymbolGrid.tsx'
import { covers } from '../Covers.tsx'
import { TableGrid } from '../grids/TableGrid.tsx'
import { insertSign } from '../files.ts'
import type { Model } from '../model.ts'

const pages = (model: Model): Group => ({
  key: 'pages',
  words: ['Pages', 'Seiten'],
  icon: File,
  blocks: [
    {
      stack: [
        menu('insert.coverPage', ['Cover page', 'Deckblatt'], BookImage, covers(model)),
        button('insert.blankPage', ['Blank page', 'Leere Seite'], File),
        button('insert.pageBreak', ['Page break', 'Seitenumbruch'], SeparatorHorizontal),
      ],
    },
  ],
})

const tables = (model: Model): Group => ({
  key: 'tables',
  words: ['Tables', 'Tabellen'],
  icon: Table,
  blocks: [
    {
      big: menu('insert.table', ['Table', 'Tabelle'], Table, [
        { key: 'grid', draw: (close) => <TableGrid onChoose={(rows, cols) => (close(), model.run({ id: 'insert.table', params: { rows, cols }, words: ['Table', 'Tabelle'] }))} /> },
        { line: true },
        { id: 'ui.table', words: ['Insert table…', 'Tabelle einfügen …'], icon: Table },
        { id: 'table.fromText', words: ['Convert text to table', 'Text in Tabelle umwandeln'] },
        { heading: ['Quick tables', 'Schnelltabellen'] },
        { id: 'table.quick', params: { kind: 'calendar' }, words: ['Calendar', 'Kalender'], icon: Calendar },
        { id: 'table.quick', params: { kind: 'tabular' }, words: ['List', 'Liste'], icon: List },
        { id: 'table.quick', params: { kind: 'matrix' }, words: ['Matrix', 'Matrix'], icon: Hash },
      ]),
    },
  ],
})

const SHAPES: readonly (readonly [string, Words])[] = [
  ['rectangle', ['Rectangle', 'Rechteck']],
  ['roundedRectangle', ['Rounded rectangle', 'Abgerundetes Rechteck']],
  ['ellipse', ['Ellipse', 'Ellipse']],
  ['triangle', ['Triangle', 'Dreieck']],
  ['diamond', ['Diamond', 'Raute']],
  ['star', ['Star', 'Stern']],
  ['heart', ['Heart', 'Herz']],
  ['line', ['Line', 'Linie']],
  ['arrow', ['Arrow', 'Pfeil']],
  ['elbowConnector', ['Elbow connector', 'Gewinkelte Verbindung']],
  ['curvedConnector', ['Curved connector', 'Gekrümmte Verbindung']],
]
const DIAGRAMS: readonly (readonly [string, Words])[] = [
  ['basicList', ['List', 'Liste']],
  ['process', ['Process', 'Prozess']],
  ['cycle', ['Cycle', 'Zyklus']],
  ['hierarchy', ['Hierarchy', 'Hierarchie']],
  ['pyramid', ['Pyramid', 'Pyramide']],
  ['radial', ['Radial', 'Radial']],
  ['matrix', ['Matrix', 'Matrix']],
  ['venn', ['Venn', 'Venn']],
]
const CHARTS: readonly (readonly [string, Words])[] = [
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

const started = (type: string) => {
  const { title, ...data } = chartStart(type, german())
  return { title, data: type === 'scatter' ? { ...data, categories: ['1', '2', '3', '4'] } : data }
}

const illustrations = (model: Model): Group => ({
  key: 'illustrations',
  words: ['Illustrations', 'Illustrationen'],
  icon: Image,
  blocks: [
    { big: button('ui.picture', ['Pictures', 'Bilder'], Image) },
    { big: menu('insert.shape', ['Shapes', 'Formen'], Shapes, SHAPES.map(([kind, words]) => ({ id: 'insert.shape', params: { kind }, words }))) },
    {
      stack: [
        menu('insert.icon', ['Icons', 'Piktogramme'], Smile, [{ key: 'icons', draw: (close) => <SignSheet onChoose={(sign) => (close(), void insertSign(model.session, sign))} /> }]),
        menu('insert.smartArt', ['Diagram', 'Schaubild'], Workflow, DIAGRAMS.map(([layout, words]) => ({ id: 'insert.smartArt', params: { layout, ...diagramStart(layout, german()) }, words }))),
        menu('insert.chart', ['Chart', 'Diagramm'], ChartColumn, CHARTS.map(([type, words]) => ({ id: 'insert.chart', params: { type, ...started(type) }, words }))),
      ],
    },
  ],
})

const links: Group = {
  key: 'links',
  words: ['Links', 'Links'],
  icon: Link2,
  blocks: [
    {
      stack: [
        menu('', ['Link', 'Link'], Link2, [
          { id: 'ui.link', words: ['Insert link…', 'Link einfügen …'], icon: Link2 },
          { id: 'insert.removeLink', words: ['Remove link', 'Link entfernen'], icon: Unlink },
        ]),
        button('ui.bookmark', ['Bookmark', 'Textmarke'], Bookmark),
        button('ui.crossReference', ['Cross-reference', 'Querverweis'], Captions),
      ],
    },
  ],
}

const comments: Group = { key: 'comments', words: ['Comments', 'Kommentare'], icon: MessageSquarePlus, blocks: [{ big: button('ui.newComment', ['Comment', 'Kommentar'], MessageSquarePlus) }] }

const strip = (id: string, last: string): Entry[] => [
  { id: 'ui.strip', params: { id, preset: 'blank' }, words: ['Blank', 'Leer'] },
  { id, params: { preset: 'blankThree' }, words: ['Three columns', 'Leer (drei Spalten)'] },
  last === 'title' ? { id: 'ui.strip', params: { id, preset: 'title' }, words: ['With title', 'Mit Titel'] } : { id, params: { preset: 'pageNumber' }, words: ['With page number', 'Mit Seitenzahl'] },
  { line: true },
]
const PLACES: readonly (readonly [string, string, Words])[] = [
  ['top', 'left', ['Top, left', 'Seitenanfang, links']],
  ['top', 'center', ['Top, centred', 'Seitenanfang, zentriert']],
  ['top', 'right', ['Top, right', 'Seitenanfang, rechts']],
  ['bottom', 'left', ['Bottom, left', 'Seitenende, links']],
  ['bottom', 'center', ['Bottom, centred', 'Seitenende, zentriert']],
  ['bottom', 'right', ['Bottom, right', 'Seitenende, rechts']],
]

const headerAndFooter: Group = {
  key: 'headerAndFooter',
  words: ['Header & footer', 'Kopf- und Fußzeile'],
  icon: PanelTop,
  blocks: [
    {
      stack: [
        menu('', ['Header', 'Kopfzeile'], PanelTop, [
          ...strip('insert.header', 'title'),
          { id: 'insert.editHeader', words: ['Edit header', 'Kopfzeile bearbeiten'] },
          { id: 'insert.removeHeader', words: ['Remove header', 'Kopfzeile entfernen'] },
        ]),
        menu('', ['Footer', 'Fußzeile'], PanelBottom, [
          ...strip('insert.footer', 'number'),
          { id: 'insert.editFooter', words: ['Edit footer', 'Fußzeile bearbeiten'] },
          { id: 'insert.removeFooter', words: ['Remove footer', 'Fußzeile entfernen'] },
        ]),
        menu('', ['Page number', 'Seitenzahl'], Hash, [
          ...PLACES.map(([position, align, words]) => ({ id: 'insert.pageNumber', params: { position, align }, words })),
          { id: 'insert.pageNumber', params: { position: 'bottom', align: 'center', format: 'x of y' }, words: ['Bottom, page x of y', 'Seitenende, Seite x von y'] },
          { id: 'insert.pageNumber', params: { position: 'current' }, words: ['At the cursor', 'An der Schreibmarke'] },
          { line: true },
          { id: 'ui.pageNumbers', words: ['Format page numbers…', 'Seitenzahlen formatieren …'] },
        ]),
      ],
    },
  ],
}

const DATES = ['d. MMMM yyyy', 'dd.MM.yyyy', 'yyyy-MM-dd', 'dddd, d. MMMM yyyy', 'M/d/yyyy', 'MMMM d, yyyy'] as const

function shownDate(format: string): string {
  const now = new Date()
  const locale = format.includes('.') ? 'de' : 'en'
  const part = (options: Intl.DateTimeFormatOptions) => new Intl.DateTimeFormat(locale, options).format(now)
  const parts: Record<string, string> = { yyyy: String(now.getFullYear()), dddd: part({ weekday: 'long' }), MMMM: part({ month: 'long' }), MM: String(now.getMonth() + 1).padStart(2, '0'), dd: String(now.getDate()).padStart(2, '0'), M: String(now.getMonth() + 1), d: String(now.getDate()) }
  return format.replace(/yyyy|dddd|MMMM|MM|dd|M|d/g, (key) => parts[key] ?? key)
}

const text = (): Group => ({
  key: 'text',
  words: ['Text', 'Text'],
  icon: Type,
  blocks: [
    { big: button('insert.textBox', ['Text box', 'Textfeld'], Square) },
    {
      stack: [
        menu('', ['Drop cap', 'Initiale'], Heading, [
          { id: 'insert.dropCap', params: { position: 'none' }, words: ['None', 'Ohne'] },
          { id: 'insert.dropCap', params: { position: 'dropped' }, words: ['In the text', 'Im Text'] },
          { id: 'insert.dropCap', params: { position: 'margin' }, words: ['In the margin', 'Im Rand'] },
        ]),
        menu('', ['Date and time', 'Datum und Uhrzeit'], Calendar, DATES.map((format) => ({ id: 'text.insert', params: { text: shownDate(format) }, words: [shownDate(format), shownDate(format)] as const }))),
        button('insert.horizontalLine', ['Horizontal line', 'Horizontale Linie'], Minus),
      ],
    },
    {
      stack: [
        button('insert.wordArt', ['Decorative text', 'Schmucktext'], WholeWord, { params: { text: yourText(german()) } }),
        button('insert.signatureLine', ['Signature line', 'Signaturzeile'], FileMinus2),
      ],
    },
  ],
})

const symbols = (model: Model): Group => ({
  key: 'symbols',
  words: ['Symbols', 'Symbole'],
  icon: Omega,
  blocks: [
    {
      stack: [
        button('ui.equation', ['Equation', 'Formel'], Sigma),
        menu('', ['Symbol', 'Symbol'], Omega, [{ key: 'symbols', draw: (close) => <SymbolGrid onChoose={(char) => (close(), model.run({ id: 'insert.symbol', params: { char }, words: ['Symbol', 'Symbol'] }))} /> }]),
      ],
    },
  ],
})

export const insert = (model: Model): Tab => ({
  key: 'insert',
  words: ['Insert', 'Einfügen'],
  groups: [pages(model), tables(model), illustrations(model), links, comments, headerAndFooter, text(), symbols(model)],
})
