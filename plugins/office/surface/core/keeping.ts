import type { Words } from './words.ts'

export type Loss = { kind: string; count: number }

const NAMES: Record<string, { one: Words; many: Words }> = {
  pictures: { one: ['picture', 'Bild'], many: ['pictures', 'Bilder'] },
  shapes: { one: ['shape', 'Form'], many: ['shapes', 'Formen'] },
  charts: { one: ['chart', 'Diagramm'], many: ['charts', 'Diagramme'] },
  pivots: { one: ['pivot table', 'PivotTable'], many: ['pivot tables', 'PivotTables'] },
  rules: { one: ['formatting rule', 'Formatierungsregel'], many: ['formatting rules', 'Formatierungsregeln'] },
  checks: { one: ['input rule', 'Eingaberegel'], many: ['input rules', 'Eingaberegeln'] },
  tables: { one: ['table', 'Tabelle'], many: ['tables', 'Tabellen'] },
  comments: { one: ['comment', 'Kommentar'], many: ['comments', 'Kommentare'] },
  equations: { one: ['equation', 'Formel'], many: ['equations', 'Formeln'] },
  notes: { one: ['footnote or endnote', 'Fuß- oder Endnote'], many: ['footnotes and endnotes', 'Fuß- und Endnoten'] },
  changes: { one: ['tracked change', 'nachverfolgte Änderung'], many: ['tracked changes', 'nachverfolgte Änderungen'] },
  notesPages: { one: ['item on a notes page', 'Element auf einer Notizseite'], many: ['items on notes pages', 'Elemente auf Notizseiten'] },
  slicers: { one: ['slicer', 'Datenschnitt'], many: ['slicers', 'Datenschnitte'] },
  animations: { one: ['slide with animations', 'Folie mit Animationen'], many: ['slides with animations', 'Folien mit Animationen'] },
}

const WHOLE: Record<string, Words> = {
  pivotLooks: ['the look of PivotCharts', 'die Gestaltung von PivotCharts'],
  macros: ['the macros', 'die Makros'],
  password: ['the password', 'das Kennwort'],
}

const COPIES: Record<string, string> = { ods: 'xlsx', csv: 'xlsx', tsv: 'xlsx', pptm: 'pptx', txt: 'docx', md: 'docx' }
const PLAIN = ['csv', 'tsv', 'txt', 'md']

const endingOf = (name: string): string => name.slice(name.lastIndexOf('.') + 1).toLowerCase()

export const copiedAs = (name: string): string => COPIES[endingOf(name)] ?? ''

export const isPlain = (name: string): boolean => PLAIN.includes(endingOf(name))

export const lossWords = ({ kind, count }: Loss): Words => {
  const whole = WHOLE[kind]
  if (whole) return whole
  const names = NAMES[kind]
  if (!names) return [`${count} ${kind}`, `${count} ${kind}`]
  const [english, german] = count === 1 ? names.one : names.many
  return [`${count} ${english}`, `${count} ${german}`]
}

export const listed = (parts: readonly string[], and: string): string => (parts.length < 2 ? (parts[0] ?? '') : `${parts.slice(0, -1).join(', ')} ${and} ${parts.at(-1)}`)
