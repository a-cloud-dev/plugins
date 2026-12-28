import { CHART_KINDS, type ChartKind } from '../charts.ts'
import type { Model } from '../model.ts'
import { check, choice, firstArea, region, same, selected, send, sendAll, sheetNow, text, said, type Choices, type Make } from './send.ts'

const things = ({ state }: Model) => state.window?.objects.find(({ kind, id }) => kind === state.chosen?.kind && id === state.chosen.id)

const nameOf = ({ type, subtype = '' }: ChartKind) => `${type}${subtype}`.toLowerCase()

const chartType: Make = (model) => {
  const thing = things(model)
  if (!thing?.chart) return null
  const now = CHART_KINDS.find((kind) => nameOf(kind) === thing.chart?.kind)
  return {
    words: ['Change chart type', 'Diagrammtyp ändern'],
    start: { kind: now ? nameOf(now) : '' },
    fields: [choice('kind', ['Type', 'Typ'], [...(now ? [] : [['', ['As it is', 'Wie jetzt']] as const]), ...CHART_KINDS.map((kind) => [nameOf(kind), kind.words] as const)])],
    done: ({ kind }) => {
      const chosen = CHART_KINDS.find((each) => nameOf(each) === kind)
      if (!chosen || chosen === now) return Promise.resolve(null)
      return send(model, 'chart.changeType', { chart: thing.id, type: chosen.type, ...(chosen.subtype ? { subtype: chosen.subtype } : {}) })
    },
  }
}

const chartData: Make = (model) => ({
  words: ['Select data', 'Daten auswählen'],
  start: { range: things(model)?.chart?.source ?? '', by: 'auto', categories: '' },
  fields: [text('range', ['Data range', 'Datenbereich'], { hint: ['Sheet1!A1:D7', 'Tabelle1!A1:D7'] }), choice('by', ['Series in', 'Datenreihen in'], [['auto', ['Recognise', 'Erkennen']], ['cols', ['Columns', 'Spalten']], ['rows', ['Rows', 'Zeilen']]]), text('categories', ['Axis labels (optional)', 'Achsenbeschriftungen (optional)'])],
  done: ({ range, by, categories }) => {
    if (!range && !categories) return Promise.resolve('')
    return send(model, 'chart.selectData', { chart: model.state.chosen?.id, ...(range ? { range } : {}), ...(by === 'auto' ? {} : { byRows: by === 'rows' }), ...(categories ? { categories } : {}) })
  },
})

const moveChart: Make = (model) => {
  const others = model.state.view.sheets.filter(({ hidden }, at) => !hidden && at !== model.state.view.sheet).map(({ name }) => name)
  if (!others.length) return said(['Move chart', 'Diagramm verschieben'], ['Add another sheet first.', 'Lege zuerst ein weiteres Blatt an.'])
  return { words: ['Move chart', 'Diagramm verschieben'], submit: ['Move', 'Verschieben'], start: { sheet: others[0] ?? '' }, fields: [choice('sheet', ['To sheet', 'In Blatt'], same(others))], done: ({ sheet }) => send(model, 'chart.move', { chart: model.state.chosen?.id, sheet }) }
}

const sparkline: Make = (model, params) => {
  const [top = 0, , bottom = 0, right = 0] = model.state.view.ranges[0] ?? []
  const beside = String.fromCharCode(65 + Math.min(25, right + 1))
  return {
    words: ['Create sparklines', 'Sparklines erstellen'],
    start: { range: firstArea(model), location: top === bottom ? `${beside}${top + 1}` : `${beside}${top + 1}:${beside}${bottom + 1}` },
    fields: [text('range', ['Data range', 'Datenbereich']), text('location', ['Location', 'Positionsbereich'])],
    done: (values) => send(model, 'insert.sparkline', { ...values, type: params?.type ?? 'line' }),
  }
}

const slicer: Make = async (model) => {
  if (!model.state.status.table) return said(['Insert slicer', 'Datenschnitt einfügen'], ['A slicer needs a table. Select a cell in a table or make one first.', 'Ein Datenschnitt braucht eine Tabelle. Wähle eine Zelle in einer Tabelle oder lege eine an.'])
  const { columns } = await region(model)
  const names = columns.map(({ title }) => title)
  return {
    words: ['Insert slicer', 'Datenschnitt einfügen'],
    submit: ['Insert', 'Einfügen'],
    start: Object.fromEntries(names.map((name, at) => [name, at === 0])),
    fields: names.map((name) => check(name, [name, name])),
    done: (values) => sendAll(model, names.filter((name) => values[name]).map((column) => ['table.insertSlicer', { column }] as const)),
  }
}

const pivotTable: Make = async (model) => {
  const { range, columns } = await region(model)
  const { table } = model.state.status
  const named = columns.filter(({ title, letter }) => title !== letter)
  const all: Choices = named.map(({ title }) => [title, [title, title]])
  return {
    words: ['Create PivotTable', 'PivotTable erstellen'],
    submit: ['Create', 'Erstellen'],
    note: ['Fields can be changed afterwards in the list on the right.', 'Felder lassen sich danach rechts in der Liste ändern.'],
    start: { source: table?.name ?? `${sheetNow(model)}${range}`, where: 'new', cell: '', row: named[0]?.title ?? '', value: named.at(-1)?.title ?? '', func: 'sum' },
    fields: [
      text('source', ['Table or range', 'Tabelle oder Bereich']),
      ...(named.length ? [choice('row', ['Rows', 'Zeilen'], all), choice('value', ['Values', 'Werte'], all), choice('func', ['Summarise by', 'Zusammenfassen nach'], [['sum', ['Sum', 'Summe']], ['count', ['Count', 'Anzahl']], ['average', ['Average', 'Mittelwert']]])] : []),
      choice('where', ['Place', 'Ort'], [['new', ['New sheet', 'Neues Blatt']], ['here', ['At the cell below', 'An der Zelle darunter']]]),
      text('cell', ['Cell', 'Zelle'], { hint: ['Sheet1!H3', 'Tabelle1!H3'] }),
    ],
    done: async ({ source, where, cell, row, value, func }) => {
      const params = { source, destination: where === 'here' && cell ? cell : 'new', ...(row ? { rows: [row] } : {}), ...(value ? { values: [{ field: value, func }] } : {}) }
      const refused = await send(model, 'insert.pivotTable', params)
      if (!refused) model.change({ pane: 'pivot' })
      return refused
    },
  }
}

const pivotChart: Make = async (model) => {
  if (!model.state.status.pivot) return said(['PivotChart', 'PivotChart'], ['Select a cell in a PivotTable first.', 'Wähle zuerst eine Zelle in einer PivotTable.'])
  await model.session.run('insert.pivotChart')
  return null
}

const pivotSource: Make = async (model) => {
  const held = await model.session.ask<{ source: string }>('pivot.fields')
  return { words: ['Change data source', 'Datenquelle ändern'], start: { source: held?.source ?? selected(model) }, fields: [text('source', ['Table or range', 'Tabelle oder Bereich'])], done: ({ source }) => send(model, 'pivot.changeSource', { source }) }
}

const accessibility: Make = async (model) => {
  const found = (await model.session.ask<{ issue: string; sheet?: string; count?: number }[]>('review.checkAccessibility')) ?? []
  const issues: Readonly<Record<string, string>> = { 'Merged cells': 'Verbundene Zellen', 'Default sheet name': 'Blatt ohne eigenen Namen', 'Missing alt text': 'Alternativtext fehlt', 'Missing alternative text': 'Alternativtext fehlt' }
  return {
    words: ['Accessibility', 'Barrierefreiheit'],
    ...(found.length ? {} : { note: ['Nothing found that makes the workbook hard to read.', 'Nichts gefunden, was das Lesen erschwert.'] as const }),
    start: Object.fromEntries(found.map(({ sheet, count }, at) => [String(at), [sheet, count && count > 1 ? `${count}×` : ''].filter(Boolean).join(' ')])),
    fields: found.map(({ issue }, at) => ({ key: String(at), words: [issue, issues[issue] ?? issue] as const, type: 'fact' as const })),
    done: () => Promise.resolve(null),
  }
}

export const objectDialogs: Readonly<Record<string, Make>> = { chartType, chartData, moveChart, sparkline, slicer, pivotTable, pivotChart, pivotSource, accessibility }
