import { Columns3, FileText, FunctionSquare, Grid3x3, Hash, Maximize2, Rows3, Scissors, Sheet, Snowflake, Sun, TableProperties, ZoomIn } from 'lucide-react'
import { button, menu, type Group, type Tab } from '../../ui/ribbon.ts'
import type { Model } from '../model.ts'

const freezing = (state: Model['state']): Group => ({
  key: 'window',
  words: ['Window', 'Fenster'],
  icon: Snowflake,
  blocks: [
    {
      big: menu('view.freezePanes', ['Freeze panes', 'Fenster fixieren'], Snowflake, [
        state.status.frozen ? { id: 'view.unfreezePanes', words: ['Unfreeze panes', 'Fixierung aufheben'], icon: Snowflake } : { id: 'view.freezePanes', params: { cell: state.view.cell.name }, words: ['Freeze above and left of the cell', 'Oberhalb und links der Zelle fixieren'], icon: Snowflake },
        { id: 'view.freezeTopRow', words: ['Freeze top row', 'Oberste Zeile fixieren'], icon: Rows3 },
        { id: 'view.freezeFirstColumn', words: ['Freeze first column', 'Erste Spalte fixieren'], icon: Columns3 },
      ]),
    },
  ],
})

export const view = ({ state, frame, dark }: Model): Tab => ({
  key: 'view',
  words: ['View', 'Ansicht'],
  groups: [
    {
      key: 'views',
      words: ['Workbook views', 'Arbeitsmappenansichten'],
      icon: Sheet,
      blocks: [
        { big: button('view.normal', ['Normal', 'Normal'], Sheet, { on: () => state.status.view === 'normal' }) },
        { big: button('view.pageLayout', ['Page layout', 'Seitenlayout'], FileText, { on: () => state.status.view === 'pageLayout' }) },
        { big: button('view.pageBreakPreview', ['Page break preview', 'Umbruchvorschau'], Scissors, { on: () => state.status.view === 'pageBreakPreview' }) },
      ],
    },
    {
      key: 'show',
      words: ['Show', 'Anzeigen'],
      icon: Grid3x3,
      blocks: [
        { stack: [button('view.gridlines', ['Gridlines', 'Gitternetzlinien'], Grid3x3, { on: () => state.status.gridlines }), button('view.headings', ['Headings', 'Überschriften'], TableProperties, { on: () => state.status.headings }), button('ui.formulaBar', ['Formula bar', 'Bearbeitungsleiste'], FunctionSquare, { on: () => frame.formulaBar })] },
        { stack: [button('view.showZeros', ['Zero values', 'Nullwerte'], Hash, { on: () => state.status.zeros })] },
      ],
    },
    {
      key: 'zoom',
      words: ['Zoom', 'Zoom'],
      icon: ZoomIn,
      blocks: [{ big: button('ui.zoom', ['100 %', '100 %'], ZoomIn, { params: { value: 1 } }) }, { big: button('ui.zoomSelection', ['Zoom to selection', 'Auf Auswahl zoomen'], Maximize2) }],
    },
    ...(state.status.view === 'pageLayout' ? [] : [freezing(state)]),
    ...(dark ? [{ key: 'darkMode', words: ['Dark mode', 'Dunkler Modus'] as const, icon: Sun, blocks: [{ big: button('ui.whitePage', ['White cells', 'Weiße Zellen'], Sun, { on: () => frame.white }) }] }] : []),
  ],
})
