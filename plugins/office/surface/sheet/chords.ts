import { Keymap, type Pressed } from '../core/keys.ts'
import type { Params } from '../core/session.ts'
import { formatParams } from './formats.ts'
import { LAST_COL, LAST_ROW } from './names.ts'
import type { Area } from './types.ts'

type Doing = readonly [id: string, params?: () => Params]
type Chosen = { ranges: readonly Area[]; inTable: boolean }

const numbers = (format: string): Doing => ['home.numberFormat', () => ({ format })]
const borders = (preset: string): Doing => ['home.borders', () => ({ preset })]
const BOLD: Doing = ['home.bold']
const ITALIC: Doing = ['home.italic']
const UNDERLINE: Doing = ['home.underline']
const REPEAT: Doing = ['ui.repeat']
const FORMULA_ABOVE: Doing = ['ui.above']
const VALUE_ABOVE: Doing = ['ui.above', () => ({ value: true })]

const EVERYWHERE: Readonly<Record<string, Doing>> = {
  'Mod+2': BOLD, 'Mod+3': ITALIC, 'Mod+4': UNDERLINE, 'Mod+5': ['home.strikethrough'],
  'Mod+Shift+1': numbers('#,##0.00'),
  'Mod+Shift+4': ['home.numberFormat', () => formatParams('Currency')],
  'Mod+Shift+5': ['home.percent'],
  'Mod+Shift+-': borders('none'),
  "Mod+'": FORMULA_ABOVE, "Mod+Shift+'": FORMULA_ABOVE, 'Mod+Shift+"': VALUE_ABOVE,
  'Mod+L': ['ui.table'],
  'Mod+Shift+Space': ['edit.selectAll'],
  'Mod+Shift+O': ['edit.goToSpecial', () => ({ kind: 'comments' })],
  'Mod+Backspace': ['ui.showCell'],
  'Alt+F1': ['insert.recommendedCharts'],
  F8: ['ui.extend'], 'Shift+F4': ['ui.findNext'],
  F4: REPEAT, F5: ['ui.goTo'], 'Shift+F5': ['ui.find'],
}
const ENGLISH: Readonly<Record<string, Doing>> = {
  'Mod+Shift+2': numbers('Time'), 'Mod+Shift+3': numbers('Short Date'), 'Mod+Shift+6': numbers('Scientific'),
  'Mod+Shift+7': borders('outside'),
  'Mod+Shift+F': ['ui.formatCells'], 'Mod+Shift+P': ['ui.formatCells'], 'Mod+Shift+U': ['ui.barHeight'],
}
const GERMAN: Readonly<Record<string, Doing>> = {
  'Mod+,': FORMULA_ABOVE, 'Mod+Shift+;': VALUE_ABOVE,
  'Mod+#': numbers('Short Date'),
  'Mod+Shift+F': BOLD, 'Mod+Shift+K': ITALIC, 'Mod+Shift+U': UNDERLINE,
}
const LINES: Readonly<Record<string, 'insert' | 'delete'>> = { 'Mod+Plus': 'insert', 'Mod+Shift+Plus': 'insert', 'Mod+Shift+=': 'insert', 'Mod+-': 'delete' }

const mapOf = (list: object) => new Keymap(Object.keys(list).map((shortcut) => ({ id: shortcut, label: '', location: '', shortcut, changes: false })))
const OWN = { en: { ...EVERYWHERE, ...ENGLISH }, de: { ...EVERYWHERE, ...GERMAN } }
const MAPS = { en: mapOf(OWN.en), de: mapOf(OWN.de), lines: mapOf(LINES) }

export function linesOf(what: 'insert' | 'delete', { ranges, inTable }: Chosen): string {
  const rows = ranges.every(([, left, , right]) => left === 0 && right === LAST_COL)
  const cols = ranges.every(([top, , bottom]) => top === 0 && bottom === LAST_ROW)
  if (cols && !rows) return `home.${what}Columns`
  return rows || inTable ? `home.${what}Rows` : `ui.${what}Cells`
}

export const lineChord = (pressed: Pressed): 'insert' | 'delete' | null => LINES[MAPS.lines.find(pressed)?.id ?? ''] ?? null

export function ownChord(pressed: Pressed, locale: 'en' | 'de'): { id: string; params?: Params } | null {
  const found = MAPS[locale].find(pressed)
  const doing = found && (OWN[locale] as Readonly<Record<string, Doing>>)[found.id]
  return doing ? { id: doing[0], params: doing[1]?.() } : null
}
