import {
  AArrowDown, AArrowUp, AlignCenter, AlignJustify, AlignLeft, AlignRight, ArrowDownAZ, Bold, CaseSensitive, ClipboardPaste, Copy, Eraser, Highlighter, Italic, IndentDecrease, IndentIncrease, List, ListOrdered, ListTree, MousePointerClick, PaintBucket, Paintbrush, Palette as PaletteIcon, Pilcrow, Replace, Scissors, Search, Square, Strikethrough, Subscript, Superscript, TextCursorInput, Type, Underline, UnfoldVertical,
} from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { Palette } from '../../ui/Colours.tsx'
import { Combo } from '../../ui/Combo.tsx'
import { button, menu, type Block, type Control, type Entry, type Group, type Tab } from '../../ui/ribbon.ts'
import { aligned, looks, type Model } from '../model.ts'
import { Styles } from '../Styles.tsx'

export const SIZES = [8, 9, 10, 10.5, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 36, 48, 72]

export const colourEntry = (model: Model, id: string, words: Words, none: Words | undefined, value: string | null, cleared: string | null): Entry => ({
  key: id,
  draw: (close) => (
    <Palette
      value={value}
      none={none}
      onChoose={(colour) => {
        close()
        model.run({ id, params: { color: colour ?? cleared }, words })
      }}
    />
  ),
})

function fontBox(model: Model): Control {
  const { look } = model.state
  return {
    kind: 'own',
    key: 'font',
    words: ['Font', 'Schriftart'],
    draw: () => <Combo words={['Font', 'Schriftart']} value={look.font ?? ''} width={148} options={model.fonts.map((font) => ({ value: font, label: font }))} free={(text) => text.length > 0} onChoose={(name) => model.run({ id: 'format.font', params: { name }, words: ['Font', 'Schriftart'] })} />,
  }
}

function sizeBox(model: Model): Control {
  const { look } = model.state
  const words: Words = ['Font size', 'Schriftgrad']
  const read = (text: string) => Number(text.replace(',', '.'))
  return {
    kind: 'own',
    key: 'size',
    words,
    draw: () => <Combo words={words} value={look.size ? String(look.size) : ''} width={58} options={SIZES.map((size) => ({ value: String(size), label: String(size) }))} free={(text) => read(text) >= 1 && read(text) <= 1638} onChoose={(size) => model.run({ id: 'format.size', params: { size: read(size) }, words })} />,
  }
}

const clipboard = (model: Model): Group => ({
  key: 'clipboard',
  words: ['Clipboard', 'Zwischenablage'],
  icon: ClipboardPaste,
  blocks: [
    { big: button('ui.paste', ['Paste', 'Einfügen'], ClipboardPaste) },
    {
      stack: [
        button('ui.cut', ['Cut', 'Ausschneiden'], Scissors),
        button('ui.copy', ['Copy', 'Kopieren'], Copy),
        button('edit.formatPainter', ['Format Painter', 'Format übertragen'], Paintbrush, { on: () => model.state.painting }),
      ],
    },
  ],
})

const CASES: readonly (readonly [string, Words])[] = [
  ['sentence', ['Sentence case.', 'Ersten Buchstaben im Satz groß']],
  ['lower', ['lowercase', 'kleinbuchstaben']],
  ['upper', ['UPPERCASE', 'GROSSBUCHSTABEN']],
  ['title', ['Capitalize Each Word', 'Jedes Wort Groß Beginnen']],
  ['toggle', ['tOGGLE cASE', 'gROSS/kLEIN umkehren']],
]

const HIGHLIGHTS: readonly (readonly [string, string, Words])[] = [
  ['yellow', 'FFFF00', ['Yellow', 'Gelb']],
  ['brightGreen', '00FF00', ['Bright green', 'Hellgrün']],
  ['turquoise', '00FFFF', ['Turquoise', 'Türkis']],
  ['pink', 'FF00FF', ['Pink', 'Rosa']],
  ['red', 'FF0000', ['Red', 'Rot']],
  ['gray25', 'C0C0C0', ['Grey', 'Grau']],
  ['none', '', ['No colour', 'Keine Farbe']],
]

const UNDERLINES: readonly (readonly [string, Words])[] = [
  ['single', ['Single', 'Einfach']],
  ['double', ['Double', 'Doppelt']],
  ['thick', ['Thick', 'Dick']],
  ['dotted', ['Dotted', 'Gepunktet']],
  ['dash', ['Dashed', 'Gestrichelt']],
  ['wave', ['Wavy', 'Gewellt']],
  ['words', ['Words only', 'Nur Wörter']],
]

const chip = (colour: string) => <i className="chip" style={{ background: colour ? `#${colour}` : 'transparent' }} />

function fontLooks(model: Model): readonly Control[] {
  const { look } = model.state
  return [
    button('format.bold', ['Bold', 'Fett'], Bold, { on: looks(model, 'bold') }),
    button('format.italic', ['Italic', 'Kursiv'], Italic, { on: looks(model, 'italic') }),
    menu('format.underline', ['Underline', 'Unterstrichen'], Underline, UNDERLINES.map(([style, words]) => ({ id: 'format.underline', params: { style }, words })), { main: true, on: looks(model, 'underline') }),
    button('format.strikethrough', ['Strikethrough', 'Durchgestrichen'], Strikethrough, { on: looks(model, 'strike') }),
    button('format.subscript', ['Subscript', 'Tiefgestellt'], Subscript, { on: looks(model, 'subscript') }),
    button('format.superscript', ['Superscript', 'Hochgestellt'], Superscript, { on: looks(model, 'superscript') }),
    menu('format.highlight', ['Text highlight colour', 'Texthervorhebungsfarbe'], Highlighter, HIGHLIGHTS.map(([color, hex, words]) => ({ id: 'format.highlight', params: { color }, words, picture: chip(hex) })), { main: true }),
    menu('', ['Font colour', 'Schriftfarbe'], Type, [colourEntry(model, 'format.color', ['Font colour', 'Schriftfarbe'], ['Automatic', 'Automatisch'], look.color ?? null, 'auto')], {
      picture: <Type size={16} strokeWidth={1.75} style={{ borderBottom: `3px solid ${look.color && look.color !== 'auto' ? `#${look.color.replace('#', '')}` : 'currentColor'}` }} aria-hidden />,
    }),
  ]
}

const font = (model: Model): Group => ({
  key: 'font',
  words: ['Font', 'Schriftart'],
  icon: Type,
  dialog: { id: 'ui.font', words: ['More font settings', 'Weitere Einstellungen zur Schriftart'] },
  blocks: [
    {
      rows: [
        [
          fontBox(model),
          sizeBox(model),
          button('format.growFont', ['Increase font size', 'Schriftgrad vergrößern'], AArrowUp),
          button('format.shrinkFont', ['Decrease font size', 'Schriftgrad verkleinern'], AArrowDown),
          menu('format.changeCase', ['Change case', 'Groß-/Kleinschreibung'], CaseSensitive, CASES.map(([mode, words]) => ({ id: 'format.changeCase', params: { mode }, words }))),
          button('format.clear', ['Clear all formatting', 'Alle Formatierungen löschen'], Eraser),
        ],
        fontLooks(model),
      ],
    },
  ],
})

const BULLETS: readonly (readonly [string, Words])[] = [
  ['•', ['Dot', 'Punkt']],
  ['◦', ['Circle', 'Kreis']],
  ['▪', ['Square', 'Quadrat']],
  ['–', ['Dash', 'Strich']],
  ['➢', ['Arrow', 'Pfeil']],
  ['✓', ['Tick', 'Haken']],
]
const NUMBERS: readonly (readonly [string, Words])[] = [
  ['numbered', ['1. 2. 3.', '1. 2. 3.']],
  ['numberedParen', ['1) 2) 3)', '1) 2) 3)']],
  ['upperLetter', ['A. B. C.', 'A. B. C.']],
  ['lowerLetter', ['a) b) c)', 'a) b) c)']],
  ['lowerRoman', ['i. ii. iii.', 'i. ii. iii.']],
]
const LEVELS: readonly (readonly [string, Words])[] = [
  ['headings', ['1 Heading, 1.1 Heading, 1.1.1 Heading', '1 Überschrift, 1.1 Überschrift, 1.1.1 Überschrift']],
  ['article', ['Article I., Section 1.01, (a)', 'Artikel I., Abschnitt 1.01, (a)']],
  ['chapter', ['Chapter 1', 'Kapitel 1']],
]
const SPACINGS = [1, 1.15, 1.5, 2, 2.5, 3]
const BORDERS: readonly (readonly [string, Words])[] = [
  ['bottom', ['Bottom border', 'Rahmenlinie unten']],
  ['top', ['Top border', 'Rahmenlinie oben']],
  ['left', ['Left border', 'Rahmenlinie links']],
  ['right', ['Right border', 'Rahmenlinie rechts']],
  ['none', ['No border', 'Kein Rahmen']],
  ['all', ['All borders', 'Alle Rahmenlinien']],
  ['outside', ['Outside borders', 'Rahmenlinien außen']],
  ['inside', ['Inside borders', 'Rahmenlinien innen']],
]

const lists = (model: Model): readonly Control[] => [
  menu('para.bullets', ['Bullets', 'Aufzählungszeichen'], List, BULLETS.map(([kind, words]) => ({ id: 'para.bullets', params: { kind }, words, picture: <b>{kind}</b> })), { main: true }),
  menu('para.numbering', ['Numbering', 'Nummerierung'], ListOrdered, [
    ...NUMBERS.map(([kind, words]) => ({ id: 'para.numbering', params: { kind }, words })),
    { line: true },
    { id: 'para.restartNumbering', words: ['Restart at 1', 'Neu beginnen mit 1'] },
  ], { main: true }),
  menu('para.multilevel', ['Multilevel list', 'Liste mit mehreren Ebenen'], ListTree, [
    { id: 'para.multilevel', params: { kind: 'legal' }, words: ['1. 1.1. 1.1.1.', '1. 1.1. 1.1.1.'] },
    { id: 'para.multilevel', params: { kind: 'outline' }, words: ['1) a) i)', '1) a) i)'] },
    ...LEVELS.map(([preset, words]) => ({ id: 'list.multilevelPreset', params: { preset }, words })),
  ]),
  button('para.outdent', ['Decrease indent', 'Einzug verkleinern'], IndentDecrease),
  button('para.indent', ['Increase indent', 'Einzug vergrößern'], IndentIncrease),
  button('ui.sort', ['Sort', 'Sortieren'], ArrowDownAZ),
  button('view.marks', ['Show paragraph marks', 'Absatzmarken anzeigen'], Pilcrow, { on: () => model.state.status.marks === true }),
]

const spacing = (model: Model): Control =>
  menu('para.lineSpacing', ['Line and paragraph spacing', 'Zeilen- und Absatzabstand'], UnfoldVertical, [
    ...SPACINGS.map((value) => ({ id: 'para.lineSpacing', params: { value }, words: [value.toFixed(2), value.toFixed(2).replace('.', ',')] as const, on: () => model.state.status.paragraph?.lineSpacing?.value === value })),
    { line: true },
    { id: 'ui.paragraph', words: ['Line spacing options…', 'Zeilenabstandsoptionen …'] },
    { id: 'para.addSpaceBefore', words: ['Add space before paragraph', 'Abstand vor Absatz hinzufügen'] },
    { id: 'para.removeSpaceAfter', words: ['Remove space after paragraph', 'Abstand nach Absatz entfernen'] },
  ])

const paragraph = (model: Model): Group => ({
  key: 'paragraph',
  words: ['Paragraph', 'Absatz'],
  icon: Pilcrow,
  dialog: { id: 'ui.paragraph', words: ['More paragraph settings', 'Weitere Einstellungen zum Absatz'] },
  blocks: [
    {
      rows: [
        lists(model),
        [
          button('para.alignLeft', ['Align left', 'Linksbündig'], AlignLeft, { on: aligned(model, 'left') }),
          button('para.alignCenter', ['Centre', 'Zentriert'], AlignCenter, { on: aligned(model, 'center') }),
          button('para.alignRight', ['Align right', 'Rechtsbündig'], AlignRight, { on: aligned(model, 'right') }),
          button('para.justify', ['Justify', 'Blocksatz'], AlignJustify, { on: aligned(model, 'justify') }),
          spacing(model),
          menu('', ['Shading', 'Schattierung'], PaintBucket, [colourEntry(model, 'para.shading', ['Shading', 'Schattierung'], ['No colour', 'Keine Farbe'], null, null)]),
          menu('para.borders', ['Borders', 'Rahmen'], Square, BORDERS.map(([kind, words]) => ({ id: 'para.borders', params: { kind }, words })), { main: false }),
        ],
      ],
    },
  ],
})

const stylesBlock = (model: Model): Block => ({ wide: { kind: 'own', key: 'styles', words: ['Styles', 'Formatvorlagen'], icon: PaletteIcon, draw: () => <Styles model={model} /> } })

const editing: Group = {
  key: 'editing',
  words: ['Editing', 'Bearbeiten'],
  icon: Search,
  blocks: [
    {
      stack: [
        button('ui.find', ['Find', 'Suchen'], Search),
        button('ui.replace', ['Replace', 'Ersetzen'], Replace),
        menu('', ['Select', 'Markieren'], MousePointerClick, [
          { id: 'select.all', words: ['Select all', 'Alles markieren'], icon: TextCursorInput },
          { id: 'select.similar', words: ['Text with similar formatting', 'Text mit ähnlicher Formatierung'] },
          { id: 'select.objects', words: ['Select objects', 'Objekte markieren'] },
        ]),
      ],
    },
  ],
}

export const home = (model: Model): Tab => ({
  key: 'home',
  words: ['Home', 'Start'],
  groups: [clipboard(model), font(model), paragraph(model), { key: 'styles', words: ['Styles', 'Formatvorlagen'], icon: PaletteIcon, dialog: { id: 'ui.style', words: ['Change or create a style', 'Formatvorlage ändern oder erstellen'] }, blocks: [stylesBlock(model)] }, editing],
})

