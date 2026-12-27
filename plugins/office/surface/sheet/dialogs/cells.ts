import type { Params } from '../../core/session.ts'
import type { Words } from '../../core/words.ts'
import type { Field, Values } from '../../ui/FormDialog.tsx'
import { FONTS } from '../fonts.ts'
import { formatParams, NUMBER_FORMATS } from '../formats.ts'
import type { Model } from '../model.ts'
import { amount, check, choice, send, sendAll, text, type Choices, type Make } from './send.ts'

const ACROSS: Choices = [
  ['General', ['General', 'Standard']],
  ['Left', ['Left', 'Links']],
  ['Center', ['Centre', 'Zentriert']],
  ['Right', ['Right', 'Rechts']],
  ['Fill', ['Fill', 'Ausfüllen']],
  ['Justify', ['Justify', 'Blocksatz']],
  ['CenterAcross', ['Centre across the selection', 'Über Auswahl zentrieren']],
]
const DOWN: Choices = [
  ['Top', ['Top', 'Oben']],
  ['Center', ['Middle', 'Zentriert']],
  ['Bottom', ['Bottom', 'Unten']],
  ['Justify', ['Justify', 'Blocksatz']],
]
const UNDERLINES: Choices = [
  ['None', ['None', 'Ohne']],
  ['Single', ['Single', 'Einfach']],
  ['Double', ['Double', 'Doppelt']],
  ['SingleAccounting', ['Single, accounting', 'Einfach (Buchhaltung)']],
  ['DoubleAccounting', ['Double, accounting', 'Doppelt (Buchhaltung)']],
]

const hex = (colour: string | null) => colour?.slice(1).toUpperCase() ?? null

const numberFields = (section?: Words): readonly Field[] => [
  choice('kind', ['Number format', 'Zahlenformat'], [['', ['–', '–']], ...NUMBER_FORMATS.map(([name, , words]) => [name, words] as const)], { section }),
  text('code', ['Own format code', 'Eigener Formatcode'], { hint: ['#,##0.00', '#.##0,00'] }),
]
const alignFields = (section?: Words): readonly Field[] => [
  choice('h', ['Horizontal', 'Horizontal'], ACROSS, { section }),
  choice('v', ['Vertical', 'Vertikal'], DOWN),
  amount('indent', ['Indent', 'Einzug'], { least: 0, most: 250 }),
  amount('rotation', ['Rotation in degrees', 'Drehung in Grad'], { least: -90, most: 90, step: 15 }),
  check('wrap', ['Wrap text', 'Textumbruch']),
  check('shrink', ['Shrink to fit', 'An Zellgröße anpassen']),
]
const fontFields: readonly Field[] = [
  text('font', ['Font', 'Schriftart'], { suggestions: FONTS, section: ['Font', 'Schrift'] }),
  amount('size', ['Size', 'Größe'], { unit: 'pt', least: 1, most: 409 }),
  choice('underline', ['Underline', 'Unterstreichung'], UNDERLINES),
  { key: 'color', words: ['Colour', 'Farbe'], type: 'colour', none: ['Automatic', 'Automatisch'] },
  check('bold', ['Bold', 'Fett']),
  check('italic', ['Italic', 'Kursiv']),
  check('strike', ['Strikethrough', 'Durchgestrichen']),
]
const rest: readonly Field[] = [
  { key: 'fill', words: ['Fill', 'Füllung'], type: 'colour', none: ['No fill', 'Keine Füllung'], section: ['Fill and protection', 'Füllung und Schutz'] },
  check('locked', ['Locked when the sheet is protected', 'Gesperrt, wenn das Blatt geschützt ist']),
  check('hidden', ['Formula hidden when the sheet is protected', 'Formel ausgeblendet, wenn das Blatt geschützt ist']),
]

function startOf(model: Model, protection: { locked?: boolean; hidden?: boolean } | undefined): Values {
  const { look } = model.state.status
  const known = NUMBER_FORMATS.find(([name, code]) => code === look.format || name === look.format)
  return { ...look, borders: null, color: hex(look.color), fill: hex(look.fill), kind: known?.[0] ?? '', code: known ? '' : look.format, locked: protection?.locked ?? true, hidden: protection?.hidden ?? false }
}

const PATHS: Readonly<Record<string, readonly [group: string, key: string]>> = {
  font: ['font', 'name'], size: ['font', 'size'], bold: ['font', 'bold'], italic: ['font', 'italic'], strike: ['font', 'strike'], underline: ['font', 'underline'],
  h: ['align', 'h'], v: ['align', 'v'], indent: ['align', 'indent'], rotation: ['align', 'rotation'], wrap: ['align', 'wrap'], shrink: ['align', 'shrink'],
  locked: ['protection', 'locked'], hidden: ['protection', 'hidden'],
}

function changesOf(values: Values, changed: ReadonlySet<string>): [string, Params][] {
  const style: Record<string, Record<string, unknown>> = {}
  for (const key of changed) {
    const path = PATHS[key]
    if (path) (style[path[0]] ??= {})[path[1]] = values[key]
  }
  const wanted: [string, Params][] = Object.keys(style).length ? [['home.formatCells', { style }]] : []
  if (changed.has('color')) wanted.push(['home.fontColor', { color: values.color ? `#${values.color}` : 'auto' }])
  if (changed.has('fill')) wanted.push(['home.fillColor', { color: values.fill ? `#${values.fill}` : 'none' }])
  if (changed.has('code') && String(values.code).trim()) wanted.push(['home.numberFormat', { format: String(values.code).trim() }])
  else if (changed.has('kind') && values.kind) wanted.push(['home.numberFormat', formatParams(String(values.kind))])
  return wanted
}

const cellForm = (words: Words, fields: readonly Field[]): Make => async (model) => {
  const cell = await model.session.ask<{ style?: { protection?: { locked: boolean; hidden: boolean } } }>('cell.get')
  return { words, fields, start: startOf(model, cell?.style?.protection), done: (values, changed) => sendAll(model, changesOf(values, changed)) }
}

const PRESETS: Choices = [
  ['outside', ['Outside', 'Außen']],
  ['inside', ['Inside', 'Innen']],
  ['all', ['All', 'Alle']],
  ['bottom', ['Bottom', 'Unten']],
  ['top', ['Top', 'Oben']],
  ['left', ['Left', 'Links']],
  ['right', ['Right', 'Rechts']],
  ['insideHorizontal', ['Inside, horizontal', 'Innen, waagerecht']],
  ['insideVertical', ['Inside, vertical', 'Innen, senkrecht']],
  ['diagonalDown', ['Diagonal down', 'Diagonal abwärts']],
  ['diagonalUp', ['Diagonal up', 'Diagonal aufwärts']],
  ['none', ['None', 'Keine']],
]
const LINES: Choices = [
  ['thin', ['Thin', 'Dünn']],
  ['medium', ['Medium', 'Mittel']],
  ['thick', ['Thick', 'Dick']],
  ['double', ['Double', 'Doppelt']],
  ['dashed', ['Dashed', 'Gestrichelt']],
  ['dotted', ['Dotted', 'Gepunktet']],
  ['hair', ['Hairline', 'Haarlinie']],
]

const borders: Make = (model) => ({
  words: ['Borders', 'Rahmen'],
  start: { preset: 'outside', style: 'thin', color: '000000' },
  fields: [choice('preset', ['Where', 'Wo'], PRESETS), choice('style', ['Line', 'Linie'], LINES), { key: 'color', words: ['Colour', 'Farbe'], type: 'colour' }],
  done: ({ preset, style, color }) => send(model, 'home.borders', { preset, ...(preset === 'none' ? {} : { style, color: `#${color}` }) }),
})

const lineSize = (rows: boolean): Make => (model) => {
  const [top, left] = model.state.view.active
  const line = (rows ? model.state.window?.rows : model.state.window?.cols)?.find(([at]) => at === (rows ? top : left))
  return {
    words: rows ? ['Row height', 'Zeilenhöhe'] : ['Column width', 'Spaltenbreite'],
    start: rows ? { size: (line?.[2] ?? 20) * 0.75 } : { size: Math.round((((line?.[2] ?? 64) - 5) / 7) * 100) / 100 },
    fields: [rows ? amount('size', ['Height', 'Höhe'], { unit: 'pt', least: 0, most: 409 }) : amount('size', ['Width in characters', 'Breite in Zeichen'], { least: 0, most: 255, fraction: true })],
    done: ({ size }) => send(model, rows ? 'home.rowHeight' : 'home.columnWidth', rows ? { points: size } : { chars: size }),
  }
}

const SHIFTS: Choices = [
  ['right', ['Shift cells right', 'Zellen nach rechts verschieben']],
  ['down', ['Shift cells down', 'Zellen nach unten verschieben']],
  ['row', ['Entire row', 'Ganze Zeile']],
  ['column', ['Entire column', 'Ganze Spalte']],
]
const BACK: Choices = [
  ['left', ['Shift cells left', 'Zellen nach links verschieben']],
  ['up', ['Shift cells up', 'Zellen nach oben verschieben']],
  ['row', ['Entire row', 'Ganze Zeile']],
  ['column', ['Entire column', 'Ganze Spalte']],
]

const shifting = (id: string, words: Words, options: Choices, first: string): Make => (model) => ({
  words,
  start: { shift: first },
  fields: [choice('shift', ['What happens to the others', 'Was mit den anderen geschieht'], options)],
  done: ({ shift }) => send(model, id, { shift }),
})

const WHATS: Choices = [
  ['all', ['Everything', 'Alles']],
  ['formulas', ['Formulas', 'Formeln']],
  ['values', ['Values', 'Werte']],
  ['formats', ['Formats', 'Formate']],
  ['comments', ['Comments', 'Kommentare']],
  ['validation', ['Validation', 'Gültigkeit']],
  ['allExceptBorders', ['Everything except borders', 'Alles außer Rahmen']],
  ['columnWidths', ['Column widths', 'Spaltenbreite']],
  ['formulasAndNumberFormats', ['Formulas and number formats', 'Formeln und Zahlenformate']],
  ['valuesAndNumberFormats', ['Values and number formats', 'Werte und Zahlenformate']],
]
const SUMS: Choices = [
  ['none', ['None', 'Keine']],
  ['add', ['Add', 'Addieren']],
  ['subtract', ['Subtract', 'Subtrahieren']],
  ['multiply', ['Multiply', 'Multiplizieren']],
  ['divide', ['Divide', 'Dividieren']],
]

const pasteSpecial: Make = (model) => ({
  words: ['Paste special', 'Inhalte einfügen'],
  submit: ['Paste', 'Einfügen'],
  start: { what: 'all', operation: 'none', skipBlanks: false, transpose: false, link: false },
  fields: [choice('what', ['Paste', 'Einfügen'], WHATS), choice('operation', ['Calculate with the cells', 'Vorgang'], SUMS), check('skipBlanks', ['Skip blanks', 'Leerzellen überspringen']), check('transpose', ['Transpose', 'Transponieren']), check('link', ['Link to the source', 'Verknüpfen'])],
  done: (values) => send(model, 'edit.pasteSpecial', { ...values }),
})

const moveCells: Make = async (model, params) => {
  const refused = await send(model, 'range.move', { to: params?.to })
  if (!refused) return null
  return {
    words: ['Replace cells', 'Zellen ersetzen'],
    submit: ['Replace', 'Ersetzen'],
    start: {},
    fields: [],
    note: ['There is already data here. Do you want to replace it?', 'Hier sind bereits Daten vorhanden. Möchtest du sie ersetzen?'],
    done: () => send(model, 'range.move', { to: params?.to, overwrite: true }),
  }
}

export const cellDialogs: Readonly<Record<string, Make>> = {
  formatCells: cellForm(['Format cells', 'Zellen formatieren'], [...numberFields(['Number', 'Zahlen']), ...alignFields(['Alignment', 'Ausrichtung']), ...fontFields, ...rest]),
  numberCells: cellForm(['Number format', 'Zahlenformat'], numberFields()),
  alignCells: cellForm(['Alignment', 'Ausrichtung'], alignFields()),
  borders,
  rowHeight: lineSize(true),
  columnWidth: lineSize(false),
  insertCells: shifting('home.insertCells', ['Insert cells', 'Zellen einfügen'], SHIFTS, 'down'),
  deleteCells: shifting('home.deleteCells', ['Delete cells', 'Zellen löschen'], BACK, 'up'),
  pasteSpecial,
  moveCells,
}
