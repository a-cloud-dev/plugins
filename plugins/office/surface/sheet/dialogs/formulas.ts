import type { Words } from '../../core/words.ts'
import type { Values } from '../../ui/FormDialog.tsx'
import { areaName } from '../names.ts'
import { amount, check, choice, same, selected, send, sheetNow, text, said, type Choices, type Make } from './send.ts'

export type Name = { name: string; refersTo: string; scope: string; comment: string }

const WHOLE: Words = ['Whole workbook', 'Ganze Arbeitsmappe']

const defineName: Make = (model, params) => {
  const held = params?.held as Name | undefined
  const sheets = model.state.view.sheets.map(({ name }) => name)
  return {
    words: held ? ['Edit name', 'Namen bearbeiten'] : ['New name', 'Neuer Name'],
    start: { name: held?.name ?? '', scope: held?.scope ?? 'Workbook', refersTo: held?.refersTo ?? `=${sheetNow(model)}${selected(model)}`, comment: held?.comment ?? '' },
    fields: [text('name', ['Name', 'Name']), text('refersTo', ['Refers to', 'Bezieht sich auf']), choice('scope', ['Applies to', 'Bereich'], [['Workbook', WHOLE], ...same(sheets)]), text('comment', ['Comment', 'Kommentar'])],
    done: (values) => (values.name ? send(model, 'formulas.defineName', { ...values, ...(held ? { oldName: held.name, oldScope: held.scope } : {}) }) : Promise.resolve('')),
  }
}

const createNames: Make = (model) => ({
  words: ['Create names from the selection', 'Namen aus Auswahl erstellen'],
  submit: ['Create', 'Erstellen'],
  start: { top: true, left: false, bottom: false, right: false },
  fields: [check('top', ['Top row', 'Oberster Zeile'], { section: ['Names from the values in the', 'Namen erstellen aus'] }), check('left', ['Left column', 'Linker Spalte']), check('bottom', ['Bottom row', 'Unterster Zeile']), check('right', ['Right column', 'Rechter Spalte'])],
  done: (values) => send(model, 'formulas.createFromSelection', { ...values }),
})

const MODES: Choices = [
  ['automatic', ['Automatic', 'Automatisch']],
  ['automaticExceptTables', ['Automatic except data tables', 'Automatisch außer bei Datentabellen']],
  ['manual', ['Manual', 'Manuell']],
]

const calculation: Make = async (model) => {
  const held = await model.session.ask<{ mode: string; iterative: boolean; maxIterations: number; maxChange: number }>('formulas.calculationOptions')
  const mode = held ? held.mode.charAt(0).toLowerCase() + held.mode.slice(1) : 'automatic'
  return {
    words: ['Calculation options', 'Berechnungsoptionen'],
    start: { mode, iterative: held?.iterative ?? false, maxIterations: held?.maxIterations ?? 100, maxChange: held?.maxChange ?? 0.001 },
    fields: [
      choice('mode', ['Calculation', 'Berechnung'], MODES),
      check('iterative', ['Calculate circular references step by step', 'Zirkelbezüge schrittweise berechnen'], { section: ['Iteration', 'Iteration'] }),
      amount('maxIterations', ['Most steps', 'Höchstens Schritte'], { least: 1, most: 32767 }),
      amount('maxChange', ['Until the change is below', 'Bis die Änderung kleiner ist als'], { least: 0, step: 0.001 }),
    ],
    done: (values, changed) => send(model, 'formulas.calculationOptions', Object.fromEntries([...changed].map((key) => [key, values[key]]))),
  }
}

type Step = { expression: string; value: unknown }
const shown = (value: unknown): string => {
  if (Array.isArray(value)) return value.slice(0, 6).map((row) => (Array.isArray(row) ? row.slice(0, 6).map(shown).join(' · ') : shown(row))).join(' / ') + (value.length > 6 ? ' …' : '')
  return value === null || value === undefined ? '–' : String(value)
}

const evaluate: Make = async (model) => {
  const found = await model.session.ask<{ formula: string | null; result: unknown; steps: Step[] }>('formulas.evaluateFormula', { cell: model.state.view.cell.name })
  if (!found) return said(['Evaluate formula', 'Formel auswerten'], ['This cell has no formula.', 'In dieser Zelle steht keine Formel.'])
  if (!found.formula) return said(['Evaluate formula', 'Formel auswerten'], ['The formula of this cell is hidden as long as the sheet is protected.', 'Die Formel dieser Zelle ist ausgeblendet, solange das Blatt geschützt ist.'])
  const steps = found.steps.slice(0, 40)
  return {
    words: ['Evaluate formula', 'Formel auswerten'],
    note: [found.formula, found.formula],
    start: Object.fromEntries(steps.map(({ value }, at) => [String(at), shown(value)])),
    fields: steps.map(({ expression }, at) => ({ key: String(at), words: [`${at + 1}. ${expression}`, `${at + 1}. ${expression}`] as const, type: 'fact' as const })),
  }
}

const goalSeek: Make = (model) => ({
  words: ['Goal seek', 'Zielwertsuche'],
  submit: ['Seek', 'Suchen'],
  start: { set: model.state.view.cell.name, to: 0, changing: '' },
  fields: [text('set', ['Set cell (with a formula)', 'Zielzelle (mit Formel)']), amount('to', ['To value', 'Zielwert'], { fraction: true }), text('changing', ['By changing cell', 'Veränderbare Zelle'])],
  done: async (values) => {
    const found = (await model.session.run('data.goalSeek', { ...values })) as { result: number; value: number; converged: boolean } | null
    if (!found) return ''
    const plain = (value: number) => Number(value.toPrecision(10))
    model.tell(found.converged ? [`Found: ${values.changing} = ${plain(found.value)}.`, `Gefunden: ${values.changing} = ${plain(found.value).toLocaleString('de')}.`] : ['No solution found. The closest value is in the cell.', 'Keine Lösung gefunden. Der nächste Wert steht in der Zelle.'])
    return null
  },
})

const dataTable: Make = (model) => ({
  words: ['Data table', 'Datentabelle'],
  start: { range: selected(model), rowInput: '', columnInput: '' },
  fields: [text('range', ['Range with the values and the formula', 'Bereich mit Werten und Formel']), text('rowInput', ['Row input cell', 'Werte aus Zeile']), text('columnInput', ['Column input cell', 'Werte aus Spalte'])],
  done: async ({ range, rowInput, columnInput }) => !rowInput && !columnInput ? '' : send(model, 'data.dataTable', { range, ...(rowInput ? { rowInput } : {}), ...(columnInput ? { columnInput } : {}) }),
})

const GOALS: Choices = [
  ['max', ['Maximum', 'Maximum']],
  ['min', ['Minimum', 'Minimum']],
  ['value', ['This value', 'Diesen Wert']],
]

const solver: Make = (model) => ({
  words: ['Solver', 'Solver'],
  submit: ['Solve', 'Lösen'],
  start: { objective: model.state.view.cell.name, goal: 'max', value: 0, variables: '', constraints: '', nonNegative: true },
  fields: [
    text('objective', ['Objective cell', 'Zielzelle']),
    choice('goal', ['Bring to', 'Bis'], GOALS),
    amount('value', ['Value', 'Wert'], { fraction: true }),
    text('variables', ['By changing cells', 'Durch Ändern der Zellen'], { hint: ['B2:B4', 'B2:B4'] }),
    text('constraints', ['Constraints, one per line', 'Nebenbedingungen, eine je Zeile'], { long: true, hint: ['B5 <= 10', 'B5 <= 10'] }),
    check('nonNegative', ['No negative values', 'Keine negativen Werte']),
  ],
  done: ({ constraints, value, ...values }) => {
    const rules = String(constraints).split('\n').map((line) => line.trim()).filter(Boolean)
    return send(model, 'data.solver', { ...values, constraints: rules, ...(values.goal === 'value' ? { value } : {}) })
  },
})

const forecast: Make = (model) => ({
  words: ['Forecast sheet', 'Prognoseblatt'],
  note: ['Needs a column of dates and one of values.', 'Braucht eine Spalte mit Datum und eine mit Werten.'],
  submit: ['Create', 'Erstellen'],
  start: { range: selected(model), periods: null },
  fields: [text('range', ['Range', 'Bereich']), amount('periods', ['Periods ahead (empty: a third of the history)', 'Zeiträume voraus (leer: ein Drittel des Verlaufs)'], { least: 1, most: 1000, empty: true })],
  done: ({ range, periods }) => send(model, 'data.forecastSheet', { ...(String(range).includes(':') ? { range } : {}), ...(periods ? { periods } : {}) }),
})

const scenarios: Make = async (model) => {
  const held = (await model.session.ask<{ scenarios: { name: string }[] }>('data.scenarioManager'))?.scenarios ?? []
  const known = held.length > 0
  const acts: Choices = [...(known ? ([['show', ['Show a scenario', 'Szenario anzeigen']]] as const) : []), ['add', ['Keep the current values as a scenario', 'Aktuelle Werte als Szenario sichern']], ...(known ? ([['delete', ['Delete a scenario', 'Szenario löschen']], ['summary', ['Write a summary sheet', 'Zusammenfassung erstellen']]] as const) : [])]
  return {
    words: ['Scenario manager', 'Szenario-Manager'],
    start: { act: acts[0]?.[0] ?? 'add', name: held[0]?.name ?? '', cells: selected(model) },
    fields: [choice('act', ['What to do', 'Was tun'], acts), text('name', ['Scenario', 'Szenario'], { suggestions: held.map(({ name }) => name) }), text('cells', ['Changing cells or result cells', 'Veränderbare Zellen oder Ergebniszellen'])],
    done: ({ act, name, cells }) => {
      if (act === 'summary') return send(model, 'data.scenarioSummary', { resultCells: cells })
      if (!name) return Promise.resolve('')
      if (act === 'add') return send(model, 'data.scenarioAdd', { name, changing: cells, replace: held.some((item) => item.name === name) })
      return send(model, act === 'show' ? 'data.scenarioShow' : 'data.scenarioDelete', { name })
    },
  }
}

const LAST_ROW = 1_048_575
const LAST_COLUMN = 16_383

const series: Make = (model) => {
  const [top = 0, left = 0, bottom = 0, right = 0] = model.state.view.ranges[0] ?? []
  const reaching = ({ direction, type, step }: Values) => {
    const stands = step === (type === 'growth' ? 1 : 0)
    if (stands || type === 'autofill') return {}
    if (direction === 'rows') return left === right ? { range: areaName([top, left, bottom, LAST_COLUMN]) } : {}
    return top === bottom ? { range: areaName([top, left, LAST_ROW, right]) } : {}
  }
  return {
    words: ['Series', 'Reihe'],
    submit: ['Fill', 'Ausfüllen'],
    start: { direction: right - left > bottom - top ? 'rows' : 'columns', type: 'linear', step: 1, stop: null, dateUnit: 'day' },
    fields: [
      choice('direction', ['Series in', 'Reihe in'], [['columns', ['Columns', 'Spalten']], ['rows', ['Rows', 'Zeilen']]]),
      choice('type', ['Type', 'Typ'], [['linear', ['Linear', 'Linear']], ['growth', ['Growth', 'Geometrisch']], ['date', ['Date', 'Datum']], ['autofill', ['AutoFill', 'AutoAusfüllen']]]),
      amount('step', ['Step', 'Inkrement'], { fraction: true }),
      amount('stop', ['Stop at (optional)', 'Endwert (optional)'], { empty: true, fraction: true }),
      choice('dateUnit', ['Date unit', 'Zeiteinheit'], [['day', ['Day', 'Tag']], ['weekday', ['Weekday', 'Wochentag']], ['month', ['Month', 'Monat']], ['year', ['Year', 'Jahr']]]),
    ],
    done: ({ stop, ...values }) => send(model, 'edit.fillSeries', { ...values, ...(stop === null ? {} : { stop, ...reaching(values) }) }),
  }
}

export const formulaDialogs: Readonly<Record<string, Make>> = { defineName, createNames, calculation, evaluate, goalSeek, dataTable, solver, forecast, scenarios, series }
