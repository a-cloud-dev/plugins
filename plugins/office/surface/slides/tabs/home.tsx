import { AlignCenter, AlignJustify, AlignLeft, AlignRight, AlignVerticalJustifyCenter, AlignVerticalJustifyEnd, AlignVerticalJustifyStart, ArrowDownUp, Bold, CaseSensitive, ClipboardPaste, Columns3, Copy, FileText, Highlighter, ImageUpscale, IndentDecrease, IndentIncrease, Italic, LayoutPanelTop, List, ListOrdered, Network, Paintbrush, PaintBucket, Plus, RemoveFormatting, Replace, RotateCcw, Scissors, Search, Section, Shapes, SquareDashed, SquareMousePointer, SquarePlus, SquareStack, Strikethrough, Subscript, Superscript, TextCursorInput, Type, Underline } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { Combo } from '../../ui/Combo.tsx'
import { SIZES } from '../../ui/look.tsx'
import { button, menu, type Control, type Entry, type Group, type Tab } from '../../ui/ribbon.ts'
import { deckColour } from '../colours.tsx'
import { DIAGRAMS } from '../diagrams.ts'
import { looks } from '../Gallery.tsx'
import type { Model } from '../model.ts'
import { layoutWords } from '../names/layouts.ts'
import { ShapeSheet } from '../Shapes.tsx'
import { Pattern } from '../Thumb.tsx'
import { arrangeMenu } from './common.ts'
import { effectsMenu, fillMenu, lineMenu, styleChoices } from './shape.tsx'

const LAYOUT_WIDTH = 128

function layoutChoices(model: Model, id: 'slide.new' | 'slide.layout') {
  const now = model.state.status.layout
  return model.outline.masters.flatMap(({ name, layouts }, master) =>
    layouts.map((layout, at) => ({ key: `${name}:${layout}:${at}`, id, params: { layout }, words: layoutWords(layout), named: true, picture: <Pattern model={model} master={master} layout={at} width={LAYOUT_WIDTH} />, on: id === 'slide.layout' && layout === now, heading: at === 0 && model.outline.masters.length > 1 ? ([name, name] as const) : undefined })),
  )
}

export const slidesGroup = (model: Model): Group => ({
  key: 'slides',
  words: ['Slides', 'Folien'],
  icon: SquareStack,
  blocks: [
    {
      big: menu(
        'slide.new',
        ['New slide', 'Neue Folie'],
        SquarePlus,
        [
          looks({ model, choices: layoutChoices(model, 'slide.new'), width: LAYOUT_WIDTH, columns: 3 }, 'new'),
          { line: true },
          { id: 'slide.duplicate', words: ['Duplicate slide', 'Folie duplizieren'], icon: Copy },
          { id: 'ui.outlineText', words: ['Slides from an outline…', 'Folien aus Gliederung …'], icon: FileText },
          { id: 'ui.reuse', words: ['Reuse slides…', 'Folien wiederverwenden …'], icon: SquareStack },
        ],
        { main: true },
      ),
    },
    {
      stack: [
        menu('slide.layout', ['Layout', 'Layout'], LayoutPanelTop, [looks({ model, choices: layoutChoices(model, 'slide.layout'), width: LAYOUT_WIDTH, columns: 3 }, 'layout')]),
        button('slide.reset', ['Reset', 'Zurücksetzen'], RotateCcw),
        menu('', ['Section', 'Abschnitt'], Section, [
          { id: 'ui.addSection', words: ['Add section…', 'Abschnitt hinzufügen …'], icon: Plus },
          { id: 'ui.renameSection', words: ['Rename section…', 'Abschnitt umbenennen …'] },
          { id: 'ui.removeSection', words: ['Remove section', 'Abschnitt entfernen'] },
          { id: 'section.removeAll', words: ['Remove all sections', 'Alle Abschnitte entfernen'] },
        ]),
      ],
    },
  ],
})

export const clipboard: Group = {
  key: 'clipboard',
  words: ['Clipboard', 'Zwischenablage'],
  icon: ClipboardPaste,
  blocks: [
    {
      big: menu(
        'ui.paste',
        ['Paste', 'Einfügen'],
        ClipboardPaste,
        [
          { id: 'edit.pasteSpecial', params: { as: 'destinationTheme' }, words: ['Use destination theme', 'Zieldesign verwenden'] },
          { id: 'edit.pasteSpecial', params: { as: 'keepSource' }, words: ['Keep source formatting', 'Ursprüngliche Formatierung beibehalten'] },
          { id: 'edit.pasteSpecial', params: { as: 'picture' }, words: ['As a picture', 'Als Grafik'] },
          { id: 'edit.pasteSpecial', params: { as: 'text' }, words: ['Text only', 'Nur den Text übernehmen'] },
        ],
        { main: true },
      ),
    },
    {
      stack: [
        button('ui.cut', ['Cut', 'Ausschneiden'], Scissors),
        menu('ui.copy', ['Copy', 'Kopieren'], Copy, [{ id: 'ui.copy', words: ['Copy', 'Kopieren'], icon: Copy }, { id: 'edit.duplicate', words: ['Duplicate', 'Duplizieren'], icon: SquareStack }], { main: true }),
        button('format.painter', ['Format painter', 'Format übertragen'], Paintbrush),
      ],
    },
  ],
}

const fontControls = (model: Model): readonly Control[] => {
  const { format } = model.state.status
  const family: Control = {
    kind: 'own',
    key: 'family',
    words: ['Font', 'Schriftart'],
    draw: () => <Combo words={['Font', 'Schriftart']} value={format.font} width={132} disabled={model.readOnly} options={model.fonts.map((name) => ({ value: name, label: name, style: { fontFamily: `"${name}"` } }))} free={(text) => text !== ''} onChoose={(name) => model.run({ id: 'format.font', params: { family: name }, words: ['Font', 'Schriftart'] })} />,
  }
  const size: Control = {
    kind: 'own',
    key: 'size',
    words: ['Font size', 'Schriftgrad'],
    draw: () => <Combo words={['Font size', 'Schriftgrad']} value={format.size === null ? '' : String(Math.round(format.size * 10) / 10)} width={58} disabled={model.readOnly} options={[...SIZES, 96].map((pt) => ({ value: String(pt), label: String(pt) }))} free={(text) => Number(text.replace(',', '.')) > 0} onChoose={(text) => model.run({ id: 'format.size', params: { size: Number(text.replace(',', '.')) }, words: ['Font size', 'Schriftgrad'] })} />,
  }
  return [family, size]
}

const CASES: readonly (readonly [string, Words])[] = [
  ['sentence', ['Sentence case', 'Ersten Buchstaben im Satz großschreiben']],
  ['lower', ['lower case', 'kleinbuchstaben']],
  ['upper', ['UPPER CASE', 'GROSSBUCHSTABEN']],
  ['title', ['Capitalise Each Word', 'Ersten Buchstaben Im Wort Großschreiben']],
  ['toggle', ['tOGGLE cASE', 'gROSS-/kLEINSCHREIBUNG umkehren']],
]
const SPACINGS: readonly (readonly [number, Words])[] = [
  [-3, ['Very tight', 'Sehr eng']],
  [-1.5, ['Tight', 'Eng']],
  [0, ['Normal', 'Normal']],
  [3, ['Loose', 'Weit']],
  [6, ['Very loose', 'Sehr weit']],
]

export const font = (model: Model): Group => {
  const { format } = model.state.status
  const mark = (id: string, words: Words, icon: typeof Bold, on: boolean) => button(id, words, icon, { on: () => on })
  return {
    key: 'font',
    words: ['Font', 'Schriftart'],
    icon: Type,
    dialog: { id: 'ui.font', words: ['Font…', 'Schriftart …'] },
    blocks: [
      {
        rows: [
          [...fontControls(model), button('format.grow', ['Increase font size', 'Schriftgrad vergrößern'], ImageUpscale), button('format.shrink', ['Decrease font size', 'Schriftgrad verkleinern'], TextCursorInput), button('format.clear', ['Clear all formatting', 'Alle Formatierungen löschen'], RemoveFormatting)],
          [
            mark('format.bold', ['Bold', 'Fett'], Bold, format.bold),
            mark('format.italic', ['Italic', 'Kursiv'], Italic, format.italic),
            mark('format.underline', ['Underline', 'Unterstrichen'], Underline, format.underline),
            button('format.textShadow', ['Text shadow', 'Textschatten'], SquareStack),
            mark('format.strikethrough', ['Strikethrough', 'Durchgestrichen'], Strikethrough, format.strike),
            mark('format.subscript', ['Subscript', 'Tiefgestellt'], Subscript, format.subscript),
            mark('format.superscript', ['Superscript', 'Hochgestellt'], Superscript, format.superscript),
            menu('', ['Character spacing', 'Zeichenabstand'], ArrowDownUp, SPACINGS.map(([pt, words]) => ({ id: 'format.spacing', params: { pt }, words }))),
            menu('', ['Change case', 'Groß-/Kleinschreibung'], CaseSensitive, CASES.map(([mode, words]) => ({ id: 'format.case', params: { mode }, words }))),
            menu('', ['Highlight colour', 'Texthervorhebungsfarbe'], Highlighter, [deckColour(model, 'format.highlight', ['Highlight colour', 'Texthervorhebungsfarbe'], { words: ['No colour', 'Keine Farbe'], params: {} })]),
            menu('', ['Font colour', 'Schriftfarbe'], Type, [deckColour(model, 'format.color', ['Font colour', 'Schriftfarbe'])]),
          ],
        ],
      },
    ],
  }
}

const BULLETS = ['•', '○', '■', '□', '◆', '➢', '✓', '–']
const NUMBERS: readonly (readonly [string, string])[] = [
  ['arabicPeriod', '1. 2. 3.'],
  ['arabicParenR', '1) 2) 3)'],
  ['romanUcPeriod', 'I. II. III.'],
  ['alphaUcPeriod', 'A. B. C.'],
  ['alphaLcParenR', 'a) b) c)'],
  ['alphaLcPeriod', 'a. b. c.'],
  ['romanLcPeriod', 'i. ii. iii.'],
]
const LINES = [1, 1.5, 2, 2.5, 3]
const DIRECTIONS: readonly (readonly [string, Words])[] = [
  ['horizontal', ['Horizontal', 'Horizontal']],
  ['rotate90', ['Rotate all text 90°', 'Gesamten Text um 90° drehen']],
  ['rotate270', ['Rotate all text 270°', 'Gesamten Text um 270° drehen']],
  ['stacked', ['Stacked', 'Gestapelt']],
]
const ANCHORS: readonly (readonly [string, Words, typeof AlignLeft])[] = [
  ['top', ['Top', 'Oben'], AlignVerticalJustifyStart],
  ['middle', ['Middle', 'Mitte'], AlignVerticalJustifyCenter],
  ['bottom', ['Bottom', 'Unten'], AlignVerticalJustifyEnd],
]

const lists = (model: Model): readonly Control[] => {
  const { format } = model.state.status
  const spacing: Entry[] = LINES.map((lines) => ({ id: 'format.lineSpacing', params: { lines }, words: [lines.toFixed(1), lines.toFixed(1).replace('.', ',')] as const }))
  return [
    menu('format.bullets', ['Bullets', 'Aufzählungszeichen'], List, [{ id: 'format.bullets', params: { on: false }, words: ['None', 'Ohne'] }, ...BULLETS.map((char) => ({ id: 'format.bullets', params: { on: true, char }, words: [`${char}  ${char}  ${char}`, `${char}  ${char}  ${char}`] as const }))], { main: true, on: () => format.bullets }),
    menu('format.numbering', ['Numbering', 'Nummerierung'], ListOrdered, [{ id: 'format.numbering', params: { on: false }, words: ['None', 'Ohne'] }, ...NUMBERS.map(([scheme, text]) => ({ id: 'format.numbering', params: { on: true, scheme }, words: [text, text] as const }))], { main: true, on: () => format.numbering }),
    button('format.outdent', ['Decrease list level', 'Listenebene verringern'], IndentDecrease),
    button('format.indent', ['Increase list level', 'Listenebene erhöhen'], IndentIncrease),
    menu('', ['Line spacing', 'Zeilenabstand'], ArrowDownUp, [...spacing, { line: true }, { id: 'ui.paragraph', words: ['Line spacing options…', 'Zeilenabstandsoptionen …'] }]),
    menu('', ['Columns', 'Spalten'], Columns3, [...[1, 2, 3].map((count) => ({ id: 'format.columns', params: { count }, words: count === 1 ? (['One column', 'Eine Spalte'] as const) : ([`${count} columns`, `${count} Spalten`] as const) })), { line: true }, { id: 'ui.columns', words: ['More columns…', 'Weitere Spalten …'] }]),
  ]
}

export const paragraph = (model: Model): Group => {
  const { format, shape } = model.state.status
  const align = (id: string, words: Words, icon: typeof AlignLeft, value: string) => button(id, words, icon, { on: () => format.align === value })
  return {
    key: 'paragraph',
    words: ['Paragraph', 'Absatz'],
    icon: AlignLeft,
    dialog: { id: 'ui.paragraph', words: ['Paragraph…', 'Absatz …'] },
    blocks: [
      { rows: [lists(model), [align('format.alignLeft', ['Align left', 'Linksbündig'], AlignLeft, 'l'), align('format.alignCenter', ['Centre', 'Zentriert'], AlignCenter, 'ctr'), align('format.alignRight', ['Align right', 'Rechtsbündig'], AlignRight, 'r'), align('format.justify', ['Justify', 'Blocksatz'], AlignJustify, 'just')]] },
      {
        stack: [
          menu('', ['Text direction', 'Textrichtung'], Type, DIRECTIONS.map(([dir, words]) => ({ id: 'format.direction', params: { dir }, words }))),
          menu('', ['Align text', 'Text ausrichten'], AlignVerticalJustifyCenter, ANCHORS.map(([anchor, words, icon]) => ({ id: 'format.anchor', params: { anchor }, words, icon, on: () => shape?.data.text?.body.anchor === anchor }))),
          menu('', ['Convert to diagram', 'In Diagramm konvertieren'], Network, DIAGRAMS.slice(0, 10).map(({ kind, words }) => ({ id: 'smartArt.fromText', params: { kind }, words }))),
        ],
      },
    ],
  }
}

export const shapesMenu = (model: Model): Control =>
  menu('', ['Shapes', 'Formen'], Shapes, [{ key: 'shapes', draw: (close) => <ShapeSheet session={model.session} onChoose={(preset, words) => (close(), model.run({ id: 'ui.shape', params: { preset }, words }))} /> }])

export const drawing = (model: Model): Group => ({
  key: 'drawing',
  words: ['Drawing', 'Zeichnung'],
  icon: Shapes,
  dialog: { id: 'ui.format', params: { open: true }, words: ['Format shape', 'Form formatieren'] },
  blocks: [
    { big: shapesMenu(model) },
    { big: arrangeMenu },
    { big: menu('shape.quickStyle', ['Quick styles', 'Schnellformat'], PaintBucket, [looks({ model, choices: styleChoices(model), width: 58, columns: 7 }, 'quick')]) },
    { stack: [fillMenu(model), lineMenu(model), effectsMenu] },
  ],
})

const editing: Group = {
  key: 'editing',
  words: ['Editing', 'Bearbeiten'],
  icon: Search,
  blocks: [
    {
      stack: [
        button('ui.find', ['Find', 'Suchen'], Search),
        menu('ui.replace', ['Replace', 'Ersetzen'], Replace, [{ id: 'ui.replace', words: ['Replace…', 'Ersetzen …'], icon: Replace }, { id: 'ui.replaceFont', words: ['Replace fonts…', 'Schriftarten ersetzen …'], icon: Type }], { main: true }),
        menu('', ['Select', 'Markieren'], SquareMousePointer, [{ id: 'edit.selectAll', words: ['Select all', 'Alles markieren'], icon: SquareDashed }, { id: 'ui.selection', params: { open: true }, words: ['Selection pane', 'Auswahlbereich'] }]),
      ],
    },
  ],
}

export const home = (model: Model): Tab => ({ key: 'home', words: ['Home', 'Start'], groups: [clipboard, slidesGroup(model), font(model), paragraph(model), drawing(model), editing] })
