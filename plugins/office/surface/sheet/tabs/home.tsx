import {
  AArrowDown, AArrowUp, AlignCenter, AlignLeft, AlignRight, AlignVerticalJustifyCenter, AlignVerticalJustifyEnd, AlignVerticalJustifyStart, ArrowDownAZ, ArrowDownToLine, ArrowUpAZ, Banknote, Bold, BetweenVerticalStart, ClipboardPaste, Copy, DecimalsArrowLeft, DecimalsArrowRight, Eraser, Filter, IndentDecrease, IndentIncrease, Italic, PaintBucket, Paintbrush, Percent, RotateCw, Scissors, Search, Sigma, SquareDashed, Strikethrough, Table, TableCellsMerge, TableProperties, TextWrap, Trash2, Type, Underline,
} from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { Combo } from '../../ui/Combo.tsx'
import { colourEntry, SIZES } from '../../ui/look.tsx'
import { button, menu, type Block, type Control, type Entry, type Group, type Tab } from '../../ui/ribbon.ts'
import { FormatCombo } from '../grids/FormatCombo.tsx'
import { CellLooks, TableLooks } from '../grids/Looks.tsx'
import { SYMBOLS } from '../formats.ts'
import { FONTS } from '../fonts.ts'
import type { Model } from '../model.ts'
import { ruleEntries } from './rules.tsx'

const FONT: Words = ['Font', 'Schriftart']
const SIZE: Words = ['Font size', 'Schriftgrad']

function fontBoxes(model: Model): readonly Control[] {
  const { look } = model.state.status
  const read = (text: string) => Number(text.replace(',', '.'))
  const off = model.readOnly
  return [
    { kind: 'own', key: 'font', words: FONT, draw: () => <Combo words={FONT} value={look.font} width={128} disabled={off} options={FONTS.map((font) => ({ value: font, label: font }))} free={(text) => text.length > 0} onChoose={(name) => model.run({ id: 'home.fontName', params: { name }, words: FONT })} /> },
    { kind: 'own', key: 'size', words: SIZE, draw: () => <Combo words={SIZE} value={String(look.size)} width={56} disabled={off} options={SIZES.map((size) => ({ value: String(size), label: String(size) }))} free={(text) => read(text) >= 1 && read(text) <= 409} onChoose={(size) => model.run({ id: 'home.fontSize', params: { size: read(size) }, words: SIZE })} /> },
  ]
}

const paste = (what: string, words: Words, more: object = {}): Entry => ({ id: 'edit.pasteSpecial', params: { what, ...more }, words })

const clipboard: Group = {
  key: 'clipboard',
  words: ['Clipboard', 'Zwischenablage'],
  icon: ClipboardPaste,
  blocks: [
    {
      big: menu('ui.paste', ['Paste', 'Einfügen'], ClipboardPaste, [
        { id: 'ui.paste', words: ['Paste', 'Einfügen'], icon: ClipboardPaste },
        paste('formulas', ['Formulas', 'Formeln']),
        paste('formulasAndNumberFormats', ['Formulas and number formats', 'Formeln und Zahlenformat']),
        paste('allExceptBorders', ['No borders', 'Keine Rahmenlinien']),
        paste('columnWidths', ['Column widths', 'Breite der Quellspalte']),
        paste('all', ['Transpose', 'Transponieren'], { transpose: true }),
        { line: true },
        paste('values', ['Values', 'Werte']),
        paste('valuesAndNumberFormats', ['Values and number formats', 'Werte und Zahlenformat']),
        paste('formats', ['Formatting', 'Formatierung']),
        paste('all', ['Link', 'Verknüpfung einfügen'], { link: true }),
        { line: true },
        { id: 'ui.pasteSpecial', words: ['Paste special…', 'Inhalte einfügen …'] },
      ], { main: true }),
    },
    { stack: [button('ui.cut', ['Cut', 'Ausschneiden'], Scissors), button('ui.copy', ['Copy', 'Kopieren'], Copy), button('ui.painter', ['Format Painter', 'Format übertragen'], Paintbrush)] },
  ],
}

const border = (preset: string, words: Words, more: object = {}): Entry => ({ id: 'home.borders', params: { preset, ...more }, words })

const BORDERS: readonly Entry[] = [
  border('bottom', ['Bottom border', 'Rahmenlinie unten']),
  border('top', ['Top border', 'Rahmenlinie oben']),
  border('left', ['Left border', 'Rahmenlinie links']),
  border('right', ['Right border', 'Rahmenlinie rechts']),
  { line: true },
  border('none', ['No border', 'Kein Rahmen']),
  border('all', ['All borders', 'Alle Rahmenlinien']),
  border('outside', ['Outside borders', 'Rahmenlinien außen']),
  border('thickOutside', ['Thick outside borders', 'Dicke Rahmenlinien außen']),
  { line: true },
  border('doubleBottom', ['Bottom double border', 'Doppelte Rahmenlinie unten']),
  border('thickBottom', ['Thick bottom border', 'Dicke Rahmenlinie unten']),
  border('topBottom', ['Top and bottom border', 'Rahmenlinie oben und unten']),
  border('topDoubleBottom', ['Top and double bottom border', 'Rahmenlinie oben und doppelt unten']),
  { line: true },
  { id: 'ui.borders', words: ['More borders…', 'Weitere Rahmenlinien …'] },
]

const hex = (colour: string | null) => colour?.slice(1).toUpperCase() ?? null
const coloured = (model: Model) => ({ run: (action: { id: string; params?: Record<string, unknown>; words: Words }) => model.run({ ...action, params: { color: /^[0-9A-F]{6}$/i.test(String(action.params?.color)) ? `#${String(action.params?.color)}` : action.params?.color } }) })

function font(model: Model): Group {
  const { look } = model.state.status
  const bar = (colour: string | null) => <i className="under" style={{ background: colour ?? 'transparent' }} />
  return {
    key: 'font',
    words: FONT,
    icon: Type,
    dialog: { id: 'ui.formatCells', words: ['Format cells', 'Zellen formatieren'] },
    blocks: [
      {
        rows: [
          [...fontBoxes(model), button('home.increaseFontSize', ['Grow font', 'Schriftgrad vergrößern'], AArrowUp), button('home.decreaseFontSize', ['Shrink font', 'Schriftgrad verkleinern'], AArrowDown)],
          [
            button('home.bold', ['Bold', 'Fett'], Bold, { on: () => look.bold }),
            button('home.italic', ['Italic', 'Kursiv'], Italic, { on: () => look.italic }),
            menu('home.underline', ['Underline', 'Unterstrichen'], Underline, [
              { id: 'home.underline', params: { style: 'single' }, words: ['Underline', 'Unterstrichen'] },
              { id: 'home.underline', params: { style: 'double' }, words: ['Double underline', 'Doppelt unterstrichen'] },
              { id: 'home.superscript', words: ['Superscript', 'Hochgestellt'] },
              { id: 'home.subscript', words: ['Subscript', 'Tiefgestellt'] },
            ], { main: true, on: () => look.underline !== 'None' }),
            button('home.strikethrough', ['Strikethrough', 'Durchgestrichen'], Strikethrough, { on: () => look.strike }),
            menu('home.borders', ['Borders', 'Rahmen'], SquareDashed, BORDERS, { main: true, params: { preset: 'bottom' } }),
            menu('home.fillColor', ['Fill colour', 'Füllfarbe'], PaintBucket, [colourEntry(coloured(model), 'home.fillColor', ['Fill colour', 'Füllfarbe'], ['No fill', 'Keine Füllung'], hex(look.fill), 'none')], { main: true, params: { color: look.fill ?? '#FFFF00' }, picture: <span className="inked"><PaintBucket size={15} aria-hidden />{bar(look.fill ?? '#FFFF00')}</span> }),
            menu('home.fontColor', ['Font colour', 'Schriftfarbe'], Type, [colourEntry(coloured(model), 'home.fontColor', ['Font colour', 'Schriftfarbe'], ['Automatic', 'Automatisch'], hex(look.color), 'auto')], { main: true, params: { color: look.color ?? '#C00000' }, picture: <span className="inked"><Type size={15} aria-hidden />{bar(look.color ?? '#C00000')}</span> }),
          ],
        ],
      },
    ],
  }
}

const turn = (angle: number | string, words: Words): Entry => ({ id: 'home.orientation', params: { angle }, words })

function alignment(model: Model): Group {
  const { look, merged } = model.state.status
  const across = (value: string) => () => look.h === value
  const down = (value: string) => () => look.v === value
  return {
    key: 'alignment',
    words: ['Alignment', 'Ausrichtung'],
    icon: AlignLeft,
    dialog: { id: 'ui.alignCells', words: ['Alignment', 'Ausrichtung'] },
    blocks: [
      {
        rows: [
          [
            button('home.alignTop', ['Top align', 'Oben ausrichten'], AlignVerticalJustifyStart, { on: down('Top') }),
            button('home.alignMiddle', ['Middle align', 'Zentriert ausrichten'], AlignVerticalJustifyCenter, { on: down('Center') }),
            button('home.alignBottom', ['Bottom align', 'Unten ausrichten'], AlignVerticalJustifyEnd, { on: down('Bottom') }),
            menu('home.orientation', ['Orientation', 'Orientierung'], RotateCw, [
              turn('counterclockwise', ['Angle counterclockwise', 'Gegen den Uhrzeigersinn drehen']),
              turn('clockwise', ['Angle clockwise', 'Im Uhrzeigersinn drehen']),
              turn('vertical', ['Vertical text', 'Vertikaler Text']),
              turn('up', ['Rotate text up', 'Text nach oben drehen']),
              turn('down', ['Rotate text down', 'Text nach unten drehen']),
              turn(0, ['Not rotated', 'Nicht gedreht']),
            ]),
          ],
          [
            button('home.alignLeft', ['Align left', 'Linksbündig'], AlignLeft, { on: across('Left') }),
            button('home.alignCenter', ['Centre', 'Zentriert'], AlignCenter, { on: across('Center') }),
            button('home.alignRight', ['Align right', 'Rechtsbündig'], AlignRight, { on: across('Right') }),
            button('home.decreaseIndent', ['Decrease indent', 'Einzug verkleinern'], IndentDecrease),
            button('home.increaseIndent', ['Increase indent', 'Einzug vergrößern'], IndentIncrease),
          ],
        ],
      },
      {
        stack: [
          button('home.wrapText', ['Wrap text', 'Zeilenumbruch'], TextWrap, { on: () => look.wrap }),
          menu(merged ? 'home.unmergeCells' : 'home.mergeCenter', ['Merge and centre', 'Verbinden und zentrieren'], TableCellsMerge, [
            { id: 'home.mergeCenter', words: ['Merge and centre', 'Verbinden und zentrieren'] },
            { id: 'home.mergeAcross', words: ['Merge across', 'Verbinden über'] },
            { id: 'home.mergeCells', words: ['Merge cells', 'Zellen verbinden'] },
            { id: 'home.unmergeCells', words: ['Unmerge cells', 'Zellverbund aufheben'] },
          ], { main: true, on: () => merged }),
        ],
      },
    ],
  }
}

function number(model: Model): Group {
  return {
    key: 'number',
    words: ['Number', 'Zahl'],
    icon: Percent,
    dialog: { id: 'ui.numberCells', words: ['Number format', 'Zahlenformat'] },
    blocks: [
      {
        rows: [
          [{ kind: 'own', key: 'format', words: ['Number format', 'Zahlenformat'], draw: () => <FormatCombo model={model} /> }],
          [
            menu('home.accounting', ['Currency', 'Währung'], Banknote, SYMBOLS.map(([, words, format]) => ({ id: 'home.numberFormat', params: { format }, words }))),
            button('home.percent', ['Percent style', 'Prozentformat'], Percent),
            button('home.comma', ['Thousands separator', 'Tausendertrennzeichen'], Sigma, { picture: <b className="glyph" data-glyph="000" aria-hidden /> }),
            button('home.increaseDecimal', ['More decimals', 'Dezimalstelle hinzufügen'], DecimalsArrowRight),
            button('home.decreaseDecimal', ['Fewer decimals', 'Dezimalstelle löschen'], DecimalsArrowLeft),
          ],
        ],
      },
    ],
  }
}

const styles = (model: Model): Group => ({
  key: 'styles',
  words: ['Styles', 'Formatvorlagen'],
  icon: TableProperties,
  blocks: [
    { big: menu('home.conditionalFormat', ['Conditional formatting', 'Bedingte Formatierung'], TableProperties, ruleEntries(model)) },
    { big: menu('home.formatAsTable', ['Format as table', 'Als Tabelle formatieren'], Table, [{ key: 'looks', draw: (close) => <TableLooks prefix="Table" value={model.state.status.table?.style ?? null} onChoose={(style) => (close(), model.run({ id: 'home.formatAsTable', params: { style }, words: ['Format as table', 'Als Tabelle formatieren'] }))} /> }]) },
    { big: menu('home.cellStyle', ['Cell styles', 'Zellenformat\u00ADvorlagen'], Paintbrush, [{ key: 'looks', draw: (close) => <CellLooks onChoose={(name) => (close(), model.run({ id: 'home.cellStyle', params: { name }, words: ['Cell styles', 'Zellenformatvorlagen'] }))} /> }]) },
  ],
})

const cells: Block = {
  stack: [
    menu('home.insertCells', ['Insert', 'Einfügen'], BetweenVerticalStart, [
      { id: 'ui.insertCells', words: ['Insert cells…', 'Zellen einfügen …'] },
      { id: 'home.insertRows', words: ['Insert rows', 'Blattzeilen einfügen'] },
      { id: 'home.insertColumns', words: ['Insert columns', 'Blattspalten einfügen'] },
      { id: 'home.insertSheet', words: ['Insert sheet', 'Blatt einfügen'] },
    ]),
    menu('home.deleteCells', ['Delete', 'Löschen'], Trash2, [
      { id: 'ui.deleteCells', words: ['Delete cells…', 'Zellen löschen …'] },
      { id: 'home.deleteRows', words: ['Delete rows', 'Blattzeilen löschen'] },
      { id: 'home.deleteColumns', words: ['Delete columns', 'Blattspalten löschen'] },
      { id: 'home.deleteSheet', words: ['Delete sheet', 'Blatt löschen'] },
    ]),
    menu('', ['Format', 'Format'], TableProperties, [
      { heading: ['Cell size', 'Zellengröße'] },
      { id: 'ui.rowHeight', words: ['Row height…', 'Zeilenhöhe …'] },
      { id: 'home.autofitRowHeight', words: ['Fit row height', 'Zeilenhöhe automatisch anpassen'] },
      { id: 'ui.columnWidth', words: ['Column width…', 'Spaltenbreite …'] },
      { id: 'home.autofitColumnWidth', words: ['Fit column width', 'Spaltenbreite automatisch anpassen'] },
      { heading: ['Visibility', 'Sichtbarkeit'] },
      { id: 'home.hideRows', words: ['Hide rows', 'Zeilen ausblenden'] },
      { id: 'home.hideColumns', words: ['Hide columns', 'Spalten ausblenden'] },
      { id: 'home.unhideRows', words: ['Unhide rows', 'Zeilen einblenden'] },
      { id: 'home.unhideColumns', words: ['Unhide columns', 'Spalten einblenden'] },
      { heading: ['Sheets', 'Blätter organisieren'] },
      { id: 'ui.renameSheet', words: ['Rename sheet', 'Blatt umbenennen'] },
      { id: 'ui.moveSheet', words: ['Move or copy sheet…', 'Blatt verschieben oder kopieren …'] },
      { heading: ['Protection', 'Schutz'] },
      { id: 'ui.protectSheet', words: ['Protect sheet…', 'Blatt schützen …'] },
      { id: 'home.lockCell', words: ['Lock cell', 'Zelle sperren'] },
      { line: true },
      { id: 'ui.formatCells', words: ['Format cells…', 'Zellen formatieren …'] },
    ]),
  ],
}

export const SUMS: readonly Entry[] = [
  { id: 'formulas.autoSum', words: ['Sum', 'Summe'] },
  { id: 'formulas.autoSum', params: { function: 'AVERAGE' }, words: ['Average', 'Mittelwert'] },
  { id: 'formulas.autoSum', params: { function: 'COUNT' }, words: ['Count numbers', 'Anzahl'] },
  { id: 'formulas.autoSum', params: { function: 'MAX' }, words: ['Max', 'Max'] },
  { id: 'formulas.autoSum', params: { function: 'MIN' }, words: ['Min', 'Min'] },
]

const editing = (model: Model): readonly Block[] => [
  {
    stack: [
      menu('formulas.autoSum', ['AutoSum', 'AutoSumme'], Sigma, SUMS, { main: true }),
      menu('', ['Fill', 'Ausfüllen'], ArrowDownToLine, [
        { id: 'edit.fillDown', words: ['Down', 'Unten'] },
        { id: 'edit.fillRight', words: ['Right', 'Rechts'] },
        { id: 'edit.fillUp', words: ['Up', 'Oben'] },
        { id: 'edit.fillLeft', words: ['Left', 'Links'] },
        { line: true },
        { id: 'ui.series', words: ['Series…', 'Datenreihe …'] },
        { id: 'edit.flashFill', words: ['Flash Fill', 'Blitzvorschau'] },
      ]),
      menu('', ['Clear', 'Löschen'], Eraser, [
        { id: 'edit.clearAll', words: ['Clear all', 'Alle löschen'] },
        { id: 'edit.clearFormats', words: ['Clear formats', 'Formate löschen'] },
        { id: 'edit.clearContents', words: ['Clear contents', 'Inhalte löschen'] },
        { id: 'edit.clearComments', words: ['Clear comments', 'Kommentare löschen'] },
        { id: 'edit.clearHyperlinks', words: ['Clear links', 'Links löschen'] },
      ]),
    ],
  },
  {
    big: menu('', ['Sort and filter', 'Sortieren und Filtern'], ArrowDownAZ, [
      { id: 'data.sortAscending', words: ['Sort ascending', 'Aufsteigend sortieren'], icon: ArrowDownAZ },
      { id: 'data.sortDescending', words: ['Sort descending', 'Absteigend sortieren'], icon: ArrowUpAZ },
      { id: 'ui.sort', words: ['Custom sort…', 'Benutzerdefiniertes Sortieren …'] },
      { line: true },
      { id: 'data.filter', words: ['Filter', 'Filter'], icon: Filter, on: () => model.state.status.filter },
      { id: 'data.clearFilter', words: ['Clear', 'Löschen'] },
      { id: 'data.reapply', words: ['Reapply', 'Erneut anwenden'] },
    ]),
  },
  {
    big: menu('', ['Find and select', 'Suchen und Auswählen'], Search, [
      { id: 'ui.find', words: ['Find…', 'Suchen …'], icon: Search },
      { id: 'ui.replace', words: ['Replace…', 'Ersetzen …'] },
      { id: 'ui.goTo', words: ['Go to…', 'Gehe zu …'] },
      { id: 'ui.goToSpecial', words: ['Go to special…', 'Inhalte auswählen …'] },
      { line: true },
      { id: 'edit.goToSpecial', params: { kind: 'formulas' }, words: ['Formulas', 'Formeln'] },
      { id: 'edit.goToSpecial', params: { kind: 'comments' }, words: ['Comments', 'Kommentare'] },
      { id: 'edit.goToSpecial', params: { kind: 'conditionalFormats' }, words: ['Conditional formatting', 'Bedingte Formatierung'] },
      { id: 'edit.goToSpecial', params: { kind: 'dataValidation' }, words: ['Data validation', 'Datenüberprüfung'] },
    ]),
  },
]

export const home = (model: Model): Tab => ({
  key: 'home',
  words: ['Home', 'Start'],
  groups: [clipboard, font(model), alignment(model), number(model), styles(model), { key: 'cells', words: ['Cells', 'Zellen'], icon: Table, blocks: [cells] }, { key: 'editing', words: ['Editing', 'Bearbeiten'], icon: Sigma, blocks: editing(model) }],
})
