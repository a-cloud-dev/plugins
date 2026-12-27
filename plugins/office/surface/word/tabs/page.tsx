import { AlignHorizontalDistributeCenter, Baseline, Columns2, Droplets, FileText, Frame, Hash, Layers, ListOrdered, PaintBucket, Palette as PaletteIcon, Ruler, Scaling, SeparatorHorizontal, SquareDashedBottom, SwatchBook, Type, UnfoldVertical, WrapText, FileInput } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { Amount } from '../../ui/Amount.tsx'
import { button, menu, type Control, type Group, type Tab } from '../../ui/ribbon.ts'
import { FONT_PAIRS } from '../model.ts'
import type { Model } from '../model.ts'
import { arrange } from './objects.tsx'
import { colourEntry } from '../../ui/look.tsx'

const SETS: readonly (readonly [string, Words])[] = [
  ['default', ['Standard', 'Standard']],
  ['basic', ['Simple', 'Einfach']],
  ['lines', ['Lines', 'Linien']],
  ['shaded', ['Shaded', 'Schattiert']],
  ['casual', ['Casual', 'Leger']],
  ['centered', ['Centred', 'Zentriert']],
  ['minimalist', ['Minimal', 'Minimalistisch']],
  ['title', ['Title', 'Titel']],
]
const SPACINGS: readonly (readonly [string, Words])[] = [
  ['default', ['Standard', 'Standard']],
  ['none', ['No spacing', 'Kein Absatzabstand']],
  ['compact', ['Compact', 'Komprimiert']],
  ['tight', ['Tight', 'Eng']],
  ['open', ['Open', 'Geöffnet']],
  ['relaxed', ['Relaxed', 'Entspannt']],
  ['double', ['Double', 'Doppelt']],
]

const same = (name: string): Words => [name, name]

const formatting = (model: Model): Group => ({
  key: 'formatting',
  words: ['Document formatting', 'Dokumentformatierung'],
  icon: SwatchBook,
  blocks: [
    { big: menu('', ['Themes', 'Designs'], SwatchBook, model.themes.map((name) => ({ id: 'design.theme', params: { name }, words: same(name) }))) },
    { big: menu('', ['Style set', 'Formatvorlagensatz'], FileText, SETS.map(([name, words]) => ({ id: 'design.styleSet', params: { name }, words }))) },
    {
      stack: [
        menu('', ['Colours', 'Farben'], PaletteIcon, model.themes.map((name) => ({ id: 'design.themeColors', params: { name }, words: same(name) }))),
        menu('', ['Fonts', 'Schriftarten'], Type, FONT_PAIRS.map(([heading, body]) => ({ id: 'design.themeFonts', params: { heading, body }, words: same(`${heading} / ${body}`) }))),
        menu('', ['Paragraph spacing', 'Absatzabstand'], UnfoldVertical, SPACINGS.map(([value, words]) => ({ id: 'design.paragraphSpacing', params: { value }, words }))),
      ],
    },
  ],
})

const background = (model: Model): Group => ({
  key: 'background',
  words: ['Page background', 'Seitenhintergrund'],
  icon: PaintBucket,
  blocks: [
    {
      stack: [
        menu('', ['Watermark', 'Wasserzeichen'], Droplets, [
          { id: 'design.watermark', params: { text: 'ENTWURF' }, words: ['DRAFT (German)', 'ENTWURF'] },
          { id: 'design.watermark', params: { text: 'VERTRAULICH' }, words: ['CONFIDENTIAL (German)', 'VERTRAULICH'] },
          { id: 'design.watermark', params: { text: 'DRAFT' }, words: ['DRAFT', 'DRAFT (englisch)'] },
          { id: 'design.watermark', params: { text: 'CONFIDENTIAL' }, words: ['CONFIDENTIAL', 'CONFIDENTIAL (englisch)'] },
          { line: true },
          { id: 'ui.watermark', words: ['Own watermark…', 'Eigenes Wasserzeichen …'] },
          { id: 'design.watermark', params: { remove: true }, words: ['Remove watermark', 'Wasserzeichen entfernen'] },
        ]),
        menu('', ['Page colour', 'Seitenfarbe'], PaintBucket, [colourEntry(model, 'design.pageColor', ['Page colour', 'Seitenfarbe'], ['No colour', 'Keine Farbe'], null, null)]),
        button('ui.pageBorders', ['Page borders', 'Seitenränder'], Frame),
      ],
    },
  ],
})

export const design = (model: Model): Tab => ({ key: 'design', words: ['Design', 'Entwurf'], groups: [formatting(model), background(model)] })

const MARGINS: readonly (readonly [string, Words])[] = [
  ['normal', ['Normal: 2.54 cm all round', 'Normal: überall 2,54 cm']],
  ['narrow', ['Narrow: 1.27 cm all round', 'Schmal: überall 1,27 cm']],
  ['moderate', ['Moderate: 2.54 cm and 1.91 cm', 'Mittel: 2,54 cm und 1,91 cm']],
  ['wide', ['Wide: 2.54 cm and 5.08 cm', 'Breit: 2,54 cm und 5,08 cm']],
  ['mirrored', ['Mirrored', 'Gespiegelt']],
]
const PAPERS: readonly (readonly [string, Words])[] = [
  ['A4', ['A4, 21 × 29.7 cm', 'A4, 21 × 29,7 cm']],
  ['A3', ['A3, 29.7 × 42 cm', 'A3, 29,7 × 42 cm']],
  ['A5', ['A5, 14.8 × 21 cm', 'A5, 14,8 × 21 cm']],
  ['Letter', ['Letter, 21.59 × 27.94 cm', 'Letter, 21,59 × 27,94 cm']],
  ['Legal', ['Legal, 21.59 × 35.56 cm', 'Legal, 21,59 × 35,56 cm']],
]
const BREAKS: readonly (readonly [string, Words])[] = [
  ['page', ['Page', 'Seite']],
  ['column', ['Column', 'Spalte']],
  ['textWrapping', ['Text wrapping', 'Textumbruch']],
]
const SECTIONS: readonly (readonly [string, Words])[] = [
  ['nextPage', ['Next page', 'Nächste Seite']],
  ['continuous', ['Continuous', 'Fortlaufend']],
  ['evenPage', ['Even page', 'Gerade Seite']],
  ['oddPage', ['Odd page', 'Ungerade Seite']],
]
const LINES: readonly (readonly [string, Words])[] = [
  ['none', ['None', 'Keine']],
  ['continuous', ['Continuous', 'Fortlaufend']],
  ['restartPage', ['Restart on each page', 'Jede Seite neu beginnen']],
  ['restartSection', ['Restart in each section', 'Jeden Abschnitt neu beginnen']],
]

const columns = (model: Model): Control => {
  const count = model.state.section?.columns.count
  const own = (n: number, words: Words) => ({ id: 'layout.columns', params: { count: n }, words, on: () => count === n })
  return menu('', ['Columns', 'Spalten'], Columns2, [
    own(1, ['One', 'Eine']),
    own(2, ['Two', 'Zwei']),
    own(3, ['Three', 'Drei']),
    { id: 'layout.columns', params: { count: 2, preset: 'left' }, words: ['Left narrow', 'Links schmal'] },
    { id: 'layout.columns', params: { count: 2, preset: 'right' }, words: ['Right narrow', 'Rechts schmal'] },
    { line: true },
    { id: 'ui.columns', words: ['More columns…', 'Weitere Spalten …'] },
  ])
}

const setup = (model: Model): Group => ({
  key: 'setup',
  words: ['Page setup', 'Seite einrichten'],
  icon: FileText,
  dialog: { id: 'ui.pageSetup', words: ['More page settings', 'Weitere Seiteneinstellungen'] },
  blocks: [
    { big: menu('', ['Margins', 'Seitenränder'], Frame, [...MARGINS.map(([preset, words]) => ({ id: 'layout.margins', params: { preset }, words })), { line: true }, { id: 'ui.pageSetup', words: ['Own margins…', 'Eigene Seitenränder …'] }]) },
    {
      stack: [
        menu('', ['Orientation', 'Ausrichtung'], Scaling, [
          { id: 'layout.orientation', params: { value: 'portrait' }, words: ['Portrait', 'Hochformat'], on: () => model.state.section?.landscape === false },
          { id: 'layout.orientation', params: { value: 'landscape' }, words: ['Landscape', 'Querformat'], on: () => model.state.section?.landscape === true },
        ]),
        menu('', ['Size', 'Format'], Ruler, PAPERS.map(([name, words]) => ({ id: 'layout.size', params: { name }, words }))),
        columns(model),
      ],
    },
    {
      stack: [
        menu('', ['Breaks', 'Umbrüche'], SeparatorHorizontal, [
          { heading: ['Page breaks', 'Seitenumbrüche'] },
          ...BREAKS.map(([kind, words]) => ({ id: 'layout.break', params: { kind }, words })),
          { heading: ['Section breaks', 'Abschnittsumbrüche'] },
          ...SECTIONS.map(([kind, words]) => ({ id: 'layout.break', params: { kind }, words })),
        ]),
        menu('', ['Line numbers', 'Zeilennummern'], ListOrdered, LINES.map(([value, words]) => ({ id: 'layout.lineNumbers', params: { value }, words }))),
        menu('', ['Hyphenation', 'Silbentrennung'], WrapText, [
          { id: 'layout.hyphenation', params: { value: false }, words: ['None', 'Keine'] },
          { id: 'layout.hyphenation', params: { value: true }, words: ['Automatic', 'Automatisch'] },
        ]),
      ],
    },
  ],
})

function paragraphs(model: Model): Group {
  const held = model.state.status.paragraph
  const amount = (key: string, words: Words, value: number, unit: 'length' | 'pt', send: (value: number) => Parameters<Model['run']>[0]): Control => ({
    kind: 'own',
    key,
    words,
    draw: () => <Amount words={words} value={value} unit={unit} step={unit === 'pt' ? 6 : 0.25} least={unit === 'pt' ? 0 : -50} onChoose={(next) => model.run(send(next))} />,
  })
  const indent = (side: 'left' | 'right', words: Words) => amount(side, words, held?.[side] ?? 0, 'length', (value) => ({ id: 'para.indents', params: { left: held?.left ?? 0, right: held?.right ?? 0, firstLine: held?.first ?? 0, [side]: value }, words }))
  const space = (side: 'before' | 'after', words: Words) => amount(side, words, held?.[side] ?? 0, 'pt', (value) => ({ id: 'para.spacing', params: { [side]: value }, words }))
  return {
    key: 'paragraph',
    words: ['Paragraph', 'Absatz'],
    icon: AlignHorizontalDistributeCenter,
    dialog: { id: 'ui.paragraph', words: ['More paragraph settings', 'Weitere Einstellungen zum Absatz'] },
    blocks: [{ stack: [indent('left', ['Indent left', 'Einzug links']), indent('right', ['Indent right', 'Einzug rechts'])] }, { stack: [space('before', ['Spacing before', 'Abstand vor']), space('after', ['Spacing after', 'Abstand nach'])] }],
  }
}

export const layout = (model: Model): Tab => ({ key: 'layout', words: ['Layout', 'Layout'], groups: [setup(model), paragraphs(model), arrange] })

const toggle = (model: Model, key: 'differentFirst' | 'differentOddEven'): boolean => (key === 'differentFirst' ? model.state.section?.titlePage === true : false)

export const headerTools = (model: Model): Tab => ({
  key: 'headerTools',
  words: ['Header & footer', 'Kopf- und Fußzeile'],
  context: true,
  groups: [
    {
      key: 'insert',
      words: ['Insert', 'Einfügen'],
      icon: Hash,
      blocks: [
        { big: menu('', ['Page number', 'Seitenzahl'], Hash, [
          { id: 'insert.pageField', words: ['Page number', 'Seitenzahl'] },
          { id: 'insert.pageNumber', params: { position: 'current', format: 'x of y' }, words: ['Page x of y', 'Seite x von y'] },
          { id: 'ui.pageNumbers', words: ['Format page numbers…', 'Seitenzahlen formatieren …'] },
        ]) },
        { stack: [button('insert.dateField', ['Date', 'Datum'], FileInput), button('ui.picture', ['Picture', 'Bild'], Layers)] },
      ],
    },
    { key: 'move', words: ['Navigation', 'Navigation'], icon: Baseline, blocks: [{ stack: [button('hf.previous', ['Previous', 'Vorherige'], SeparatorHorizontal), button('hf.next', ['Next', 'Nächste'], SeparatorHorizontal), button('layout.linkToPrevious', ['Link to previous', 'Mit vorheriger verknüpfen'], Layers)] }] },
    {
      key: 'options',
      words: ['Options', 'Optionen'],
      icon: SquareDashedBottom,
      blocks: [{ stack: [button('layout.differentFirstPage', ['Different first page', 'Erste Seite anders'], FileText, { on: () => toggle(model, 'differentFirst') }), button('layout.differentOddEven', ['Different odd and even pages', 'Gerade und ungerade Seiten anders'], FileText)] }],
    },
    { key: 'close', words: ['Close', 'Schließen'], icon: SquareDashedBottom, blocks: [{ big: button('insert.closeHeader', ['Close header and footer', 'Kopf- und Fußzeile schließen'], SquareDashedBottom) }] },
  ],
})
