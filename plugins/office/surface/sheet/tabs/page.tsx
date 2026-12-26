import { ArrowDownToLine, ArrowUpToLine, Brush, FileText, Grid3x3, Layers, Palette, PanelTop, Printer, Rows3, Scaling, Scissors, Smartphone, Type } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { Tick } from '../../ui/Tick.tsx'
import { button, menu, type Control, type Tab } from '../../ui/ribbon.ts'
import type { Model } from '../model.ts'

const THEMES = ['Craft', 'Slate', 'Meadow', 'Ember', 'Ocean', 'Orchid', 'Graphite']
const PAPERS = ['A3', 'A4', 'A5', 'Letter', 'Legal', 'Tabloid']
const MARGINS: readonly (readonly [string, Words])[] = [
  ['normal', ['Normal', 'Normal']],
  ['wide', ['Wide', 'Breit']],
  ['narrow', ['Narrow', 'Schmal']],
]
const FITS: readonly (readonly [Words, object])[] = [
  [['Not scaled', 'Keine Skalierung'], { scale: 100 }],
  [['Sheet on one page', 'Blatt auf einer Seite darstellen'], { width: 1, height: 1 }],
  [['All columns on one page', 'Alle Spalten auf einer Seite darstellen'], { width: 1, height: 0 }],
  [['All rows on one page', 'Alle Zeilen auf einer Seite darstellen'], { width: 0, height: 1 }],
]

const tick = (model: Model, key: string, id: string, words: Words, on: boolean): Control => ({ kind: 'own', key, words, draw: () => <Tick words={words} on={on} onChange={(value) => model.run({ id, params: { on: value }, words })} /> })

export function arrange(model: Model): Tab['groups'][number] {
  const { chosen } = model.state
  const where = chosen ?? { kind: 'none', id: 0 }
  const id = (name: string) => (chosen ? name : 'ui.nothing')
  return {
    key: 'arrange',
    words: ['Arrange', 'Anordnen'],
    icon: Layers,
    blocks: [
      {
        stack: [
          menu(id('arrange.bringForward'), ['Bring forward', 'Ebene nach vorne'], ArrowUpToLine, [
            { id: 'arrange.bringForward', params: { ...where }, words: ['Bring forward', 'Ebene nach vorne'] },
            { id: 'arrange.bringForward', params: { ...where, toFront: true }, words: ['Bring to front', 'In den Vordergrund'] },
          ]),
          menu(id('arrange.sendBackward'), ['Send backward', 'Ebene nach hinten'], ArrowDownToLine, [
            { id: 'arrange.sendBackward', params: { ...where }, words: ['Send backward', 'Ebene nach hinten'] },
            { id: 'arrange.sendBackward', params: { ...where, toBack: true }, words: ['Send to back', 'In den Hintergrund'] },
          ]),
        ],
      },
    ],
  }
}

export function layout(model: Model): Tab {
  const { setup, state } = model
  const area = 'pageLayout.printArea'
  return {
    key: 'layout',
    words: ['Page Layout', 'Seitenlayout'],
    groups: [
      {
        key: 'themes',
        words: ['Themes', 'Designs'],
        icon: Palette,
        blocks: [
          { big: menu('pageLayout.theme', ['Themes', 'Designs'], Palette, THEMES.map((name) => ({ id: 'pageLayout.theme', params: { name }, words: [name, name] }))) },
          { stack: [menu('pageLayout.themeColors', ['Colours', 'Farben'], Brush, THEMES.map((name) => ({ id: 'pageLayout.themeColors', params: { name }, words: [name, name] }))), button('ui.themeFonts', ['Fonts', 'Schriftarten'], Type)] },
        ],
      },
      {
        key: 'setup',
        words: ['Page setup', 'Seite einrichten'],
        icon: FileText,
        dialog: { id: 'ui.pageSetup', words: ['Page setup', 'Seite einrichten'] },
        blocks: [
          { big: menu('pageLayout.margins', ['Margins', 'Seiten\u00ADränder'], FileText, [...MARGINS.map(([preset, words]) => ({ id: 'pageLayout.margins', params: { preset }, words })), { line: true }, { id: 'ui.pageSetup', words: ['Custom margins…', 'Benutzerdefinierte Seitenränder …'] }]) },
          {
            big: menu('pageLayout.orientation', ['Orientation', 'Ausrichtung'], Smartphone, [
              { id: 'pageLayout.orientation', params: { orientation: 'portrait' }, words: ['Portrait', 'Hochformat'], on: () => setup?.orientation.toLowerCase() === 'portrait' },
              { id: 'pageLayout.orientation', params: { orientation: 'landscape' }, words: ['Landscape', 'Querformat'], on: () => setup?.orientation.toLowerCase() === 'landscape' },
            ]),
          },
          { big: menu('pageLayout.size', ['Size', 'Format'], Scaling, PAPERS.map((paper) => ({ id: 'pageLayout.size', params: { paper }, words: [paper, paper], on: () => setup?.paper === paper }))) },
          {
            stack: [
              menu(area, ['Print area', 'Druckbereich'], Printer, [
                { id: area, words: ['Set print area', 'Druckbereich festlegen'] },
                { id: area, params: { clear: true }, words: ['Clear print area', 'Druckbereich aufheben'] },
              ]),
              menu('pageLayout.breaks', ['Breaks', 'Umbrüche'], Scissors, [
                { id: 'pageLayout.breaks', params: { insert: true }, words: ['Insert page break', 'Seitenumbruch einfügen'] },
                { id: 'pageLayout.breaks', params: { remove: true }, words: ['Remove page break', 'Seitenumbruch entfernen'] },
                { id: 'pageLayout.breaks', params: { reset: true }, words: ['Reset all page breaks', 'Alle Seitenumbrüche zurücksetzen'] },
              ]),
              button('ui.printTitles', ['Print titles', 'Drucktitel'], Rows3),
            ],
          },
        ],
      },
      {
        key: 'scale',
        words: ['Scale to fit', 'An Format anpassen'],
        icon: Scaling,
        blocks: [{ stack: [menu('pageLayout.scaleToFit', ['Fit to pages', 'An Seiten anpassen'], Scaling, FITS.map(([words, params]) => ({ id: 'pageLayout.scaleToFit', params: { ...params }, words }))), button('ui.scale', [`Scale: ${setup?.scale ?? 100}%`, `Skalierung: ${setup?.scale ?? 100} %`], Scaling), button('ui.headerFooter', ['Header and footer', 'Kopf- und Fußzeile'], PanelTop)] }],
      },
      {
        key: 'options',
        words: ['Sheet options', 'Blattoptionen'],
        icon: Grid3x3,
        blocks: [
          { stack: [tick(model, 'grid', 'view.gridlines', ['Show gridlines', 'Gitternetz anzeigen'], state.status.gridlines), tick(model, 'gridPrint', 'pageLayout.printGridlines', ['Print gridlines', 'Gitternetz drucken'], setup?.gridlines === true)] },
          { stack: [tick(model, 'heads', 'view.headings', ['Show headings', 'Überschriften anzeigen'], state.status.headings), tick(model, 'headsPrint', 'pageLayout.printHeadings', ['Print headings', 'Überschriften drucken'], setup?.headings === true)] },
        ],
      },
      arrange(model),
    ],
  }
}
