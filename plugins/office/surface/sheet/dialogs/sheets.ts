import type { Params } from '../../core/session.ts'
import type { Words } from '../../core/words.ts'
import type { Field } from '../../ui/FormDialog.tsx'
import type { Model } from '../model.ts'
import { amount, check, choice, firstArea, same, send, sendAll, text, said, type Choices, type Make } from './send.ts'

const visible = (model: Model): Choices => model.state.view.sheets.flatMap(({ name, hidden }, at) => (hidden ? [] : [[String(at), [`Before ${name}`, `Vor ${name}`]] as const]))

const moveSheet: Make = (model, params) => ({
  words: ['Move or copy sheet', 'Blatt verschieben oder kopieren'],
  start: { to: String(model.state.view.sheets.length), copy: false },
  fields: [choice('to', ['Where', 'Wohin'], [...visible(model), [String(model.state.view.sheets.length), ['To the end', 'Ans Ende']]]), check('copy', ['Create a copy', 'Kopie erstellen'])],
  done: ({ to, copy }) => {
    const sheet = Number(params?.sheet ?? model.state.view.sheet)
    const wanted = Number(to)
    return send(model, 'sheet.move', { sheet, to: !copy && wanted > sheet ? wanted - 1 : wanted, copy })
  },
})

const unhideSheet: Make = (model) => {
  const hidden = model.state.view.sheets.flatMap(({ name, hidden: off }) => (off ? [name] : []))
  if (!hidden.length) return said(['Unhide sheet', 'Blatt einblenden'], ['No sheet is hidden.', 'Es ist kein Blatt ausgeblendet.'])
  return { words: ['Unhide sheet', 'Blatt einblenden'], start: { sheet: hidden[0] ?? '' }, fields: [choice('sheet', ['Sheet', 'Blatt'], same(hidden))], done: ({ sheet }) => send(model, 'sheet.unhide', { sheet }) }
}

const ALLOWED: readonly (readonly [string, Words])[] = [
  ['formatCells', ['Format cells', 'Zellen formatieren']],
  ['formatColumns', ['Format columns', 'Spalten formatieren']],
  ['formatRows', ['Format rows', 'Zeilen formatieren']],
  ['insertRows', ['Insert rows', 'Zeilen einfügen']],
  ['insertColumns', ['Insert columns', 'Spalten einfügen']],
  ['deleteRows', ['Delete rows', 'Zeilen löschen']],
  ['deleteColumns', ['Delete columns', 'Spalten löschen']],
  ['sort', ['Sort', 'Sortieren']],
  ['autofilter', ['Use filters', 'AutoFilter verwenden']],
]

const protectSheet: Make = (model) => ({
  words: ['Protect sheet', 'Blatt schützen'],
  submit: ['Protect', 'Schützen'],
  start: { password: '' },
  fields: [text('password', ['Password to unprotect (optional)', 'Kennwort zum Aufheben (optional)']), ...ALLOWED.map(([key, words], at) => check(key, words, at ? {} : { section: ['Everyone may still', 'Alle dürfen weiterhin'] }))],
  done: ({ password, ...allowed }) => send(model, 'review.protectSheet', { ...allowed, ...(password ? { password } : {}) }),
})

const unprotect = (id: string, words: Words, more: Params = {}): Make => async (model) => {
  const refused = await send(model, id, more)
  if (!refused) return null
  return { words, start: { password: '' }, fields: [text('password', ['Password', 'Kennwort'])], done: ({ password }) => send(model, id, { ...more, password }) }
}

const protectWorkbook: Make = async (model) => ({
  words: ['Protect workbook', 'Arbeitsmappe schützen'],
  note: ['Sheets cannot be added, moved, renamed or deleted while the workbook is protected.', 'Solange die Arbeitsmappe geschützt ist, lassen sich Blätter nicht hinzufügen, verschieben, umbenennen oder löschen.'],
  start: { on: 'true', password: '' },
  fields: [choice('on', ['Protection', 'Schutz'], [['true', ['On', 'Ein']], ['false', ['Off', 'Aus']]]), text('password', ['Password (optional)', 'Kennwort (optional)'])],
  done: ({ on, password }) => send(model, 'review.protectWorkbook', { on: on === 'true', ...(password ? { password } : {}) }),
})

const INCH = 72
const SIDES = ['left', 'right', 'top', 'bottom', 'header', 'footer']

const pageSetup: Make = (model) => {
  const { setup } = model
  const side = (key: string, fallback: number) => (setup?.margins[SIDES.indexOf(key)] ?? fallback) * INCH
  const length = (key: string, words: Words, more: { section?: Words } = {}): Field => ({ key, words, type: 'number', unit: 'length', least: 0, step: 0.25, ...more })
  return {
    words: ['Page setup', 'Seite einrichten'],
    start: { orientation: setup?.orientation.toLowerCase() ?? 'portrait', paper: setup?.paper || 'A4', scale: setup?.scale ?? 100, top: side('top', 0.75), bottom: side('bottom', 0.75), left: side('left', 0.7), right: side('right', 0.7), header: side('header', 0.3), footer: side('footer', 0.3), centerH: setup?.center_h ?? false, centerV: setup?.center_v ?? false, gridlines: setup?.gridlines ?? false, headings: setup?.headings ?? false },
    fields: [
      choice('orientation', ['Orientation', 'Ausrichtung'], [['portrait', ['Portrait', 'Hochformat']], ['landscape', ['Landscape', 'Querformat']]], { section: ['Page', 'Papierformat'] }),
      choice('paper', ['Paper', 'Papier'], same(['A3', 'A4', 'A5', 'Letter', 'Legal', 'Tabloid'])),
      amount('scale', ['Scale', 'Skalierung'], { unit: 'percent', least: 10, most: 400, step: 5 }),
      length('top', ['Top', 'Oben'], { section: ['Margins', 'Seitenränder'] }),
      length('bottom', ['Bottom', 'Unten']),
      length('left', ['Left', 'Links']),
      length('right', ['Right', 'Rechts']),
      length('header', ['Header', 'Kopfzeile']),
      length('footer', ['Footer', 'Fußzeile']),
      check('centerH', ['Centre horizontally', 'Horizontal zentrieren'], { section: ['Sheet', 'Tabelle'] }),
      check('centerV', ['Centre vertically', 'Vertikal zentrieren']),
      check('gridlines', ['Print gridlines', 'Gitternetzlinien drucken']),
      check('headings', ['Print headings', 'Zeilen- und Spaltenüberschriften drucken']),
    ],
    done: (values, changed) => {
      const own = Object.fromEntries([...changed].filter((key) => !SIDES.includes(key)).map((key) => [key, values[key]]))
      const sides = changed.size && SIDES.some((key) => changed.has(key)) ? { margins: Object.fromEntries(SIDES.map((key) => [key, Number(values[key]) / INCH])) } : {}
      return send(model, 'pageLayout.pageSetup', { ...own, ...sides })
    },
  }
}
const scale: Make = (model) => ({
  words: ['Scale to fit', 'An Format anpassen'],
  start: { scale: model.setup?.scale ?? 100, width: model.setup?.fit_to?.[0] ?? null, height: model.setup?.fit_to?.[1] ?? null },
  fields: [amount('width', ['Pages wide (empty: automatic)', 'Seiten breit (leer: automatisch)'], { least: 0, most: 1000, empty: true }), amount('height', ['Pages tall (empty: automatic)', 'Seiten hoch (leer: automatisch)'], { least: 0, most: 1000, empty: true }), amount('scale', ['or scale to', 'oder skalieren auf'], { unit: 'percent', least: 10, most: 400, step: 5 })],
  done: ({ width, height, scale: percent }, changed) => send(model, 'pageLayout.scaleToFit', changed.has('width') || changed.has('height') ? { width: Number(width ?? 0), height: Number(height ?? 0) } : { scale: percent }),
})

const FIELDS: Words = ['&[Page] page, &[Pages] pages, &[Date] date, &[Tab] sheet, &[File] file', '&[Page] Seite, &[Pages] Seiten, &[Date] Datum, &[Tab] Blatt, &[File] Datei']
const PLACES = ['left', 'center', 'right'] as const
const PLACE_WORDS: Readonly<Record<string, Words>> = { left: ['Left', 'Links'], center: ['Centre', 'Mitte'], right: ['Right', 'Rechts'] }

function sectionsOf(spec: string): Record<string, string> {
  const found: Record<string, string> = { left: '', center: '', right: '' }
  const parts = spec.split(/&([LCR])/)
  if (parts[0]) found.center = parts[0]
  for (let at = 1; at < parts.length; at += 2) found[{ L: 'left', C: 'center', R: 'right' }[parts[at] ?? ''] ?? 'center'] = parts[at + 1] ?? ''
  const named = (text: string) => text.replaceAll('&P', '&[Page]').replaceAll('&N', '&[Pages]').replaceAll('&D', '&[Date]').replaceAll('&T', '&[Time]').replaceAll('&A', '&[Tab]').replaceAll('&F', '&[File]')
  return Object.fromEntries(Object.entries(found).map(([key, value]) => [key, named(value)]))
}

const headerFooter: Make = async (model) => {
  const held = await model.session.ask<{ header: string; footer: string }>('pageLayout.headerFooter')
  const start = Object.fromEntries((['header', 'footer'] as const).flatMap((part) => Object.entries(sectionsOf(held?.[part] ?? '')).map(([place, value]) => [`${part}.${place}`, value])))
  return {
    words: ['Header and footer', 'Kopf- und Fußzeile'],
    note: FIELDS,
    start,
    fields: (['header', 'footer'] as const).flatMap((part) => PLACES.map((place, at) => text(`${part}.${place}`, PLACE_WORDS[place] ?? ['', ''], at ? {} : { section: part === 'header' ? ['Header', 'Kopfzeile'] : ['Footer', 'Fußzeile'] }))),
    done: (values, changed) => sendAll(model, [...changed].map((key) => ['pageLayout.headerFooter', { part: key.split('.')[0], section: key.split('.')[1], text: values[key] }])),
  }
}

const lines = (held: readonly [number, number] | null | undefined, name: (at: number) => string) => (held ? `${name(held[0])}:${name(held[1])}` : '')

const printTitles: Make = (model) => ({
  words: ['Print titles', 'Drucktitel'],
  start: { rows: lines(model.setup?.title_rows, (at) => String(at + 1)), cols: lines(model.setup?.title_cols, (at) => String.fromCharCode(65 + at)) },
  fields: [text('rows', ['Rows repeated on every page', 'Wiederholungszeilen oben'], { hint: ['1:1', '1:1'] }), text('cols', ['Columns repeated on every page', 'Wiederholungsspalten links'], { hint: ['A:A', 'A:A'] })],
  done: ({ rows, cols }) => send(model, 'pageLayout.printTitles', { rows, cols }),
})

const themeFonts: Make = (model) => ({
  words: ['Fonts of the theme', 'Schriftarten des Designs'],
  start: { major: 'Calibri', minor: 'Calibri' },
  fields: [text('major', ['Headings', 'Überschriften']), text('minor', ['Body', 'Textkörper'])],
  done: ({ major, minor }) => send(model, 'pageLayout.themeFonts', { major, minor }),
})

const COUNTS: readonly (readonly [string, Words])[] = [
  ['sheets', ['Sheets', 'Blätter']],
  ['endOfSheet', ['Last cell', 'Letzte Zelle']],
  ['cellsWithData', ['Cells with data', 'Zellen mit Daten']],
  ['formulas', ['Formulas', 'Formeln']],
  ['tables', ['Tables', 'Tabellen']],
  ['charts', ['Charts', 'Diagramme']],
  ['names', ['Names', 'Namen']],
  ['comments', ['Comments', 'Kommentare']],
]

const statistics: Make = async (model) => {
  const held = await model.session.ask<Record<'sheet' | 'workbook', Record<string, string | number>>>('review.workbookStatistics')
  const facts = (['sheet', 'workbook'] as const).flatMap((part) => COUNTS.filter(([key]) => held?.[part][key] !== undefined).map(([key, words]) => ({ key: `${part}.${key}`, words, part, value: held?.[part][key] ?? 0 })))
  const heading: Record<string, Words> = { sheet: ['This sheet', 'Dieses Blatt'], workbook: ['Whole workbook', 'Ganze Arbeitsmappe'] }
  return {
    words: ['Workbook statistics', 'Arbeitsmappenstatistik'],
    start: Object.fromEntries(facts.map(({ key, value }) => [key, value])),
    fields: facts.map(({ key, words, part }, at) => ({ key, words, type: 'fact' as const, ...(facts[at - 1]?.part === part ? {} : { section: heading[part] }) })),
    done: () => Promise.resolve(null),
  }
}

const goTo: Make = async (model) => {
  const list = await model.session.ask<{ names?: (string | { name: string })[]; recent?: string[] }>('edit.goTo', { list: true })
  const names = (list?.names ?? []).map((name) => (typeof name === 'string' ? name : name.name))
  return { words: ['Go to', 'Gehe zu'], submit: ['Go', 'Los'], start: { reference: '' }, fields: [text('reference', ['Cell, range or name', 'Zelle, Bereich oder Name'], { suggestions: [...names, ...(list?.recent ?? [])], hint: ['B5 or Sheet2!A1:C3', 'B5 oder Tabelle2!A1:C3'] })], done: async ({ reference }) => (String(reference).trim() ? send(model, 'edit.goTo', { reference, record: true }) : '') }
}

const KINDS: Choices = [
  ['blanks', ['Blanks', 'Leerzellen']],
  ['constants', ['Constants', 'Konstanten']],
  ['formulas', ['Formulas', 'Formeln']],
  ['errors', ['Errors', 'Fehler']],
  ['numbers', ['Numbers', 'Zahlen']],
  ['text', ['Text', 'Text']],
  ['comments', ['Comments', 'Kommentare']],
  ['conditionalFormats', ['Conditional formatting', 'Bedingte Formate']],
  ['dataValidation', ['Data validation', 'Datenüberprüfung']],
  ['currentRegion', ['Current region', 'Aktueller Bereich']],
  ['visible', ['Visible cells only', 'Nur sichtbare Zellen']],
  ['lastCell', ['Last cell', 'Letzte Zelle']],
]

const goToSpecial: Make = (model) => ({ words: ['Go to special', 'Inhalte auswählen'], submit: ['Select', 'Auswählen'], start: { kind: 'blanks' }, fields: [choice('kind', ['Select', 'Auswählen'], KINDS)], done: ({ kind }) => send(model, 'edit.goToSpecial', { kind }) })

const link: Make = (model) => {
  const { cell } = model.state.view
  return {
    words: ['Link', 'Link'],
    start: { target: cell.link ?? '', text: cell.text, tooltip: '' },
    fields: [text('target', ['Address, email or cell', 'Adresse, E-Mail oder Zelle'], { hint: ['example.org or Sheet2!A1', 'beispiel.de oder Tabelle2!A1'] }), text('text', ['Text to show', 'Anzuzeigender Text']), text('tooltip', ['Tip when pointing', 'Tipp beim Zeigen'])],
    done: ({ target, text: shown, tooltip }) => {
      const typed = String(target).trim()
      if (!typed) return cell.link ? send(model, 'insert.link', { remove: true }) : Promise.resolve('')
      const place = typed.includes('!') || /^\$?[A-Za-z]{1,3}\$?\d+$/.test(typed)
      const address = place || /^[a-z][a-z0-9+.-]*:/i.test(typed) ? typed : typed.includes('@') ? `mailto:${typed}` : `https://${typed}`
      return send(model, 'insert.link', { target: address, ...(shown && shown !== cell.text ? { text: shown } : {}), ...(tooltip ? { tooltip } : {}) })
    },
  }
}

const remark = (id: string, words: Words): Make => (model) => {
  const { name, comment } = model.state.view.cell
  const place: Words = [`For ${name}`, `Zu ${name}`]
  const { author } = model.session
  const how = (words: Words, submit: Words, start: string, params: (typed: string) => Params, command = id) => ({
    words,
    submit,
    start: { text: start },
    fields: [text('text', place, { long: true })],
    done: ({ text: typed }: { text?: unknown }) => (String(typed).trim() ? send(model, command, { ...params(String(typed)), cell: name }) : Promise.resolve('')),
  })
  if (!comment) return how(words, ['Add', 'Hinzufügen'], '', (typed) => ({ text: typed, author }))
  if (comment.threaded) return how(comment.author ? [`Reply to ${comment.author}`, `${comment.author} antworten`] : ['Reply', 'Antworten'], ['Reply', 'Antworten'], '', (typed) => ({ text: typed, author }), 'review.replyComment')
  return how(['Edit note', 'Notiz bearbeiten'], ['Save', 'Speichern'], comment.text, (typed) => ({ text: typed }), 'review.newNote')
}

export const sheetDialogs: Readonly<Record<string, Make>> = {
  moveSheet, unhideSheet, protectSheet, protectWorkbook, pageSetup, scale, headerFooter, printTitles, themeFonts, statistics, goTo, goToSpecial, link,
  unprotectSheet: unprotect('review.unprotectSheet', ['Unprotect sheet', 'Blattschutz aufheben']),
  newComment: remark('review.newComment', ['New comment', 'Neuer Kommentar']),
  newNote: remark('review.newNote', ['New note', 'Neue Notiz']),
}
