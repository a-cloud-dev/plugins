import { AppWindow, AudioLines, CalendarDays, ChartColumn, Film, Hash, Image, Images, Link2, MessageSquarePlus, MousePointerClick, Network, Omega, PanelBottom, Shapes, SquarePlus, Star, Table, Type, WholeWord } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { SymbolGrid } from '../../ui/SymbolGrid.tsx'
import { button, menu, type Tab } from '../../ui/ribbon.ts'
import { CHARTS, chartStart, DIAGRAM_GROUPS, DIAGRAMS } from '../diagrams.ts'
import { around, looks, type Choice } from '../Gallery.tsx'
import { TableGrid } from '../../word/grids/TableGrid.tsx'
import type { Model } from '../model.ts'
import { SignSheet } from '../Shapes.tsx'
import { shapesMenu, slidesGroup } from './home.tsx'

const german = (): boolean => document.documentElement.lang.startsWith('de')

export function chartChoices(model: Model, id: 'insert.chart' | 'chart.type'): readonly Choice[] {
  const now = model.state.status.shape?.data.kind.kind
  const [width, height] = model.state.view.size
  return CHARTS.flatMap(([heading, kinds]) =>
    kinds.map(([type, words], at) => ({ key: type, id, params: id === 'chart.type' ? { type } : { type, ...chartStart(type, german()) }, words, on: id === 'chart.type' && now === type, heading: at === 0 ? heading : undefined, area: id === 'chart.type' ? around(model) : ([width * 0.14, height * 0.14, width * 0.72, height * 0.72] as const) })),
  )
}

const diagramChoices = (model: Model): readonly Choice[] => {
  const items = german() ? ['Erstens', 'Zweitens', 'Drittens'] : ['First', 'Second', 'Third']
  return DIAGRAMS.map(({ kind, words, group }, at) => ({ key: kind, id: 'insert.smartArt', params: { kind, items }, words, heading: DIAGRAMS[at - 1]?.group === group ? undefined : DIAGRAM_GROUPS[group] }))
}

const wordArts = (model: Model): readonly Choice[] => {
  const text = german() ? 'Dein Text' : 'Your text'
  const [width, height] = model.state.view.size
  return Array.from({ length: 8 }, (_, style) => ({ key: String(style), id: 'insert.wordArt', params: { text, style }, words: [`Style ${style + 1}`, `Stil ${style + 1}`] as Words, area: [width * 0.2, height * 0.36, width * 0.6, height * 0.24] as const }))
}

export const insert = (model: Model): Tab => ({
  key: 'insert',
  words: ['Insert', 'Einfügen'],
  groups: [
    { ...slidesGroup(model), blocks: slidesGroup(model).blocks.slice(0, 1), icon: SquarePlus },
    { key: 'tables', words: ['Tables', 'Tabellen'], icon: Table, blocks: [{ big: menu('insert.table', ['Table', 'Tabelle'], Table, [{ key: 'grid', draw: (close) => <TableGrid onChoose={(rows, cols) => (close(), model.run({ id: 'insert.table', params: { rows, cols }, words: ['Table', 'Tabelle'] }))} /> }, { id: 'ui.tableSize', words: ['Insert table…', 'Tabelle einfügen …'], icon: Table }]) }] },
    { key: 'images', words: ['Images', 'Bilder'], icon: Image, blocks: [{ big: button('ui.picture', ['Pictures', 'Bilder'], Image) }, { big: button('ui.photoAlbum', ['Photo album', 'Fotoalbum'], Images) }] },
    {
      key: 'illustrations',
      words: ['Illustrations', 'Illustrationen'],
      icon: Shapes,
      blocks: [
        { big: shapesMenu(model) },
        { big: menu('', ['Icons', 'Piktogramme'], Star, [{ key: 'signs', draw: (close) => <SignSheet session={model.session} onChoose={(name, words) => (close(), model.run({ id: 'insert.icon', params: { name }, words }))} /> }]) },
        { big: menu('', ['Diagram', 'Diagrammgrafik'], Network, [looks({ model, choices: diagramChoices(model), width: 100, columns: 5 }, 'diagrams')]) },
        { big: menu('', ['Chart', 'Diagramm'], ChartColumn, [looks({ model, choices: chartChoices(model, 'insert.chart'), width: 100, columns: 4 }, 'charts')]) },
      ],
    },
    {
      key: 'links',
      words: ['Links', 'Links'],
      icon: Link2,
      blocks: [
        { big: menu('', ['Zoom', 'Zoom'], AppWindow, [{ id: 'ui.zoomSummary', words: ['Summary zoom…', 'Zusammenfassungszoom …'] }, { id: 'ui.zoomSection', words: ['Section zoom…', 'Abschnittszoom …'] }, { id: 'ui.zoomSlide', words: ['Slide zoom…', 'Folienzoom …'] }]) },
        { big: button('ui.link', ['Link', 'Link'], Link2) },
        { big: button('ui.action', ['Action', 'Aktion'], MousePointerClick) },
      ],
    },
    { key: 'comments', words: ['Comments', 'Kommentare'], icon: MessageSquarePlus, blocks: [{ big: button('ui.newComment', ['Comment', 'Kommentar'], MessageSquarePlus) }] },
    {
      key: 'text',
      words: ['Text', 'Text'],
      icon: Type,
      blocks: [
        { big: button('ui.textBox', ['Text box', 'Textfeld'], Type) },
        { big: button('ui.headerFooter', ['Header and footer', 'Kopf- und Fußzeile'], PanelBottom) },
        { stack: [menu('', ['Text art', 'Schmucktext'], WholeWord, [looks({ model, choices: wordArts(model), width: 118, columns: 4 }, 'wordArt')]), button('ui.dateTime', ['Date and time', 'Datum und Uhrzeit'], CalendarDays), button('insert.slideNumber', ['Slide number', 'Foliennummer'], Hash)] },
      ],
    },
    { key: 'symbols', words: ['Symbols', 'Symbole'], icon: Omega, blocks: [{ big: menu('insert.symbol', ['Symbol', 'Symbol'], Omega, [{ key: 'symbols', draw: (close) => <SymbolGrid onChoose={(text) => (close(), model.run({ id: 'insert.symbol', params: { text }, words: ['Symbol', 'Symbol'] }))} /> }]) }] },
    { key: 'media', words: ['Media', 'Medien'], icon: Film, blocks: [{ big: button('ui.video', ['Video', 'Video'], Film) }, { big: button('ui.audio', ['Audio', 'Audio'], AudioLines) }] },
  ],
})
