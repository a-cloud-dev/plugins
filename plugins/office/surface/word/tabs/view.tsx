import { Columns3, FileText, Globe, Hand, ListTree, Maximize2, Ruler, ScrollText, Sun, ZoomIn } from 'lucide-react'
import { button, type Tab } from '../../ui/ribbon.ts'
import type { Model } from '../model.ts'

export const view = (model: Model): Tab => {
  const mode = (value: string) => () => model.state.shown.mode === value
  return {
    key: 'view',
    words: ['View', 'Ansicht'],
    groups: [
      {
        key: 'views',
        words: ['Views', 'Ansichten'],
        icon: FileText,
        blocks: [
          { big: button('view.printLayout', ['Print layout', 'Seitenlayout'], FileText, { on: mode('print') }) },
          { big: button('view.webLayout', ['Web layout', 'Weblayout'], Globe, { on: mode('web') }) },
          { stack: [button('view.outline', ['Outline', 'Gliederung'], ListTree, { on: mode('outline') }), button('view.draft', ['Draft', 'Entwurf'], ScrollText, { on: mode('draft') })] },
        ],
      },
      {
        key: 'show',
        words: ['Show', 'Anzeigen'],
        icon: Ruler,
        blocks: [
          {
            stack: [
              button('ui.ruler', ['Ruler', 'Lineal'], Ruler, { on: () => model.frame.ruler }),
              button('table.viewGridlines', ['Table gridlines', 'Gitternetzlinien der Tabelle'], Columns3, { on: () => model.state.shown.tableGridlines }),
              button('ui.navigation', ['Navigation pane', 'Navigationsbereich'], ListTree, { on: () => model.frame.navigation }),
            ],
          },
        ],
      },
      {
        key: 'zoom',
        words: ['Zoom', 'Zoom'],
        icon: ZoomIn,
        blocks: [
          { big: button('ui.zoom', ['100 %', '100 %'], ZoomIn, { params: { value: 1 } }) },
          { stack: [button('ui.zoom', ['One page', 'Eine Seite'], FileText, { params: { fit: 'page' } }), button('ui.zoom', ['Page width', 'Seitenbreite'], Maximize2, { params: { fit: 'width' } })] },
        ],
      },
      ...(model.dark ? [{ key: 'darkMode', words: ['Dark mode', 'Dunkler Modus'] as const, icon: Sun, blocks: [{ big: button('ui.whitePage', ['White page', 'Weiße Seite'], Sun, { on: () => model.frame.white }) }] }] : []),
      ...(model.state.view.story === 'header' ? [{ key: 'close', words: ['Close', 'Schließen'] as const, icon: Hand, blocks: [{ big: button('insert.closeHeader', ['Close header', 'Kopfzeile schließen'], Hand) }] }] : []),
    ],
  }
}
