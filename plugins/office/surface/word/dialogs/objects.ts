import { sized } from '../Crop.tsx'
import type { Cropping } from '../model.ts'
import { send, type Make } from './send.ts'

const splitCells: Make = (model) => ({
  words: ['Split cells', 'Zellen teilen'],
  start: { columns: 2, rows: 1 },
  fields: [
    { key: 'columns', words: ['Columns', 'Spalten'], type: 'number', unit: 'plain', least: 1, most: 63 },
    { key: 'rows', words: ['Rows', 'Zeilen'], type: 'number', unit: 'plain', least: 1, most: 100 },
  ],
  done: ({ columns, rows }) => send(model, 'table.split', { columns: Math.round(Number(columns)), rows: Math.round(Number(rows)) }),
})

const deleteCells: Make = (model) => ({
  words: ['Delete cells', 'Zellen löschen'],
  start: { what: 'left' },
  fields: [
    {
      key: 'what',
      words: ['Delete', 'Löschen'],
      type: 'choice',
      options: [
        ['left', ['Cells, move the rest left', 'Zellen, Rest nach links verschieben']],
        ['up', ['Cells, move the rest up', 'Zellen, Rest nach oben verschieben']],
        ['deleteRow', ['Whole row', 'Ganze Zeile']],
        ['deleteColumn', ['Whole column', 'Ganze Spalte']],
      ],
    },
  ],
  done: ({ what }) => (what === 'left' || what === 'up' ? send(model, 'surface.deleteCells', { up: what === 'up' }) : send(model, `table.${String(what)}`, {})),
})

const tableSort: Make = (model) => ({
  words: ['Sort table', 'Tabelle sortieren'],
  start: { column: 1, order: 'up', header: true },
  fields: [
    { key: 'column', words: ['Column', 'Spalte'], type: 'number', unit: 'plain', least: 1, most: 63 },
    { key: 'order', words: ['Order', 'Reihenfolge'], type: 'choice', options: [['up', ['Ascending', 'Aufsteigend']], ['down', ['Descending', 'Absteigend']]] },
    { key: 'header', words: ['The first row is a heading', 'Die erste Zeile ist eine Überschrift'], type: 'check' },
  ],
  done: ({ column, order, header }) => send(model, 'table.sort', { column: Math.round(Number(column)) - 1, descending: order === 'down', header }),
})

const tableFormula: Make = (model) => ({
  words: ['Formula', 'Formel'],
  start: { formula: '=SUM(ABOVE)' },
  fields: [{ key: 'formula', words: ['Formula', 'Formel'], type: 'text', suggestions: ['=SUM(ABOVE)', '=SUM(LEFT)', '=AVERAGE(ABOVE)', '=COUNT(ABOVE)', '=PRODUCT(LEFT)'] }],
  done: ({ formula }) => send(model, 'table.formula', { formula }),
})

const tableProperties: Make = (model) => {
  const held = model.state.table
  return {
    words: ['Table properties', 'Tabelleneigenschaften'],
    start: { align: held?.align ?? 'left', indent: held?.indent ?? 0, width: held?.width ?? null, wrapping: held?.wrapping ?? 'none', rowHeight: held?.row?.height ?? null, rowHeightRule: held?.row?.heightRule === 'exact' ? 'exact' : 'atLeast', allowBreak: !held?.row?.cantSplit, headerRow: held?.row?.header ?? false, columnWidth: held?.columnWidth ?? null },
    fields: [
      { key: 'align', section: ['Table', 'Tabelle'], words: ['Alignment', 'Ausrichtung'], type: 'choice', options: [['left', ['Left', 'Links']], ['center', ['Centred', 'Zentriert']], ['right', ['Right', 'Rechts']]] },
      { key: 'indent', words: ['Indent from left', 'Einzug von links'], type: 'number', unit: 'length', step: 0.25 },
      { key: 'width', words: ['Preferred width', 'Bevorzugte Breite'], type: 'number', unit: 'length', step: 0.5, empty: true },
      { key: 'wrapping', words: ['Text wrapping', 'Textumbruch'], type: 'choice', options: [['none', ['None', 'Ohne']], ['around', ['Around', 'Umgebend']]] },
      { key: 'rowHeight', section: ['Row', 'Zeile'], words: ['Height', 'Höhe'], type: 'number', unit: 'length', step: 0.25, empty: true },
      { key: 'rowHeightRule', words: ['Rule', 'Regel'], type: 'choice', options: [['atLeast', ['At least', 'Mindestens']], ['exact', ['Exactly', 'Genau']]] },
      { key: 'allowBreak', words: ['Row may break across pages', 'Zeilenwechsel auf Seiten zulassen'], type: 'check' },
      { key: 'headerRow', words: ['Repeat as heading on every page', 'Auf jeder Seite als Überschrift wiederholen'], type: 'check' },
      { key: 'columnWidth', section: ['Column', 'Spalte'], words: ['Width', 'Breite'], type: 'number', unit: 'length', step: 0.25 },
    ],
    done: (values, changed) => (changed.size ? send(model, 'table.properties', Object.fromEntries([...changed].map((key) => [key, values[key]]))) : undefined),
  }
}

const altText: Make = async (model) => {
  const held = await model.session.ask<{ object?: { alt?: string } }>('picture.altText')
  return {
    words: ['Alt text', 'Alternativtext'],
    start: { text: held?.object?.alt ?? '', decorative: false },
    fields: [
      { key: 'text', words: ['What does the picture show?', 'Was zeigt das Bild?'], type: 'text', long: true },
      { key: 'decorative', words: ['Only decoration', 'Nur dekorativ'], type: 'check' },
    ],
    done: (values) => send(model, 'picture.altText', values),
  }
}

const cropNumbers: Make = async (model) => {
  const held = await model.session.ask<Cropping>('surface.picture')
  if (!held) return null
  const [left, top, right, bottom] = held.crop.map((part) => Math.round(part * 1000) / 10) as [number, number, number, number]
  const side = (key: string, words: readonly [string, string]) => ({ key, words, type: 'number' as const, unit: 'percent' as const, step: 1, least: 0, most: 95 })
  return {
    words: ['Crop', 'Zuschneiden'],
    start: { left, top, right, bottom },
    fields: [side('left', ['Left', 'Links']), side('top', ['Top', 'Oben']), side('right', ['Right', 'Rechts']), side('bottom', ['Bottom', 'Unten'])],
    done: ({ left, top, right, bottom }) => send(model, 'picture.crop', sized([Number(left) / 100, Number(top) / 100, Number(right) / 100, Number(bottom) / 100], held)),
  }
}

export const objectDialogs: Readonly<Record<string, Make>> = { splitCells, deleteCells, tableSort, tableFormula, tableProperties, altText, cropNumbers }
