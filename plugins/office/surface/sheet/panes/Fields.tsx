import { X } from 'lucide-react'
import { useEffect, useState, type DragEvent } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import { FUNCTIONS } from '../dialogs/data.ts'
import type { Model } from '../model.ts'

type Area = 'filters' | 'columns' | 'rows' | 'values'
type Placed = { field: string; group?: string; sort?: string; func?: string; name?: string; showAs?: string; selected?: readonly string[] | null }
type Report = { fields: readonly { name: string; numeric: boolean; date: boolean; areas: readonly Area[]; samples: readonly string[] }[] } & Record<Area, readonly Placed[]>

const AREAS: readonly (readonly [Area, Words])[] = [
  ['filters', ['Filters', 'Filter']],
  ['columns', ['Columns', 'Spalten']],
  ['rows', ['Rows', 'Zeilen']],
  ['values', ['Values', 'Werte']],
]
const SHOWN: readonly (readonly [string, Words])[] = [
  ['normal', ['As they are', 'Wie berechnet']],
  ['percentOfGrandTotal', ['% of grand total', '% des Gesamtergebnisses']],
  ['percentOfColumnTotal', ['% of column', '% des Spaltenergebnisses']],
  ['percentOfRowTotal', ['% of row', '% des Zeilenergebnisses']],
  ['runningTotal', ['Running total', 'Laufende Summe']],
  ['rank', ['Rank', 'Rang']],
]
const GROUPS: readonly (readonly [string, Words])[] = [
  ['none', ['Every date', 'Jedes Datum']],
  ['days', ['Days', 'Tage']],
  ['months', ['Months', 'Monate']],
  ['quarters', ['Quarters', 'Quartale']],
  ['years', ['Years', 'Jahre']],
]
const SORTS: readonly (readonly [string, Words])[] = [
  ['asc', ['Ascending', 'Aufsteigend']],
  ['desc', ['Descending', 'Absteigend']],
  ['none', ['As in the data', 'Wie in den Daten']],
]

function Pick({ label, value, options, onChoose }: { label: Words; value: string; options: readonly (readonly [string, Words])[]; onChoose: (value: string) => void }) {
  const say = useWords()
  return (
    <select className="ac-field" aria-label={say(label)} value={value} onChange={(event) => onChoose(event.currentTarget.value)}>
      {options.map(([key, words]) => (
        <option key={key} value={key}>
          {say(words)}
        </option>
      ))}
    </select>
  )
}

function Item({ area, held, report, act }: { area: Area; held: Placed; report: Report; act: (id: string, params: object) => void }) {
  const say = useWords()
  const { field } = held
  const known = report.fields.find(({ name }) => name === field)
  const name = held.name ?? field
  const pack = (event: DragEvent) => event.dataTransfer.setData('text/plain', JSON.stringify({ field: name, from: area }))
  return (
    <li draggable onDragStart={pack} className="placed">
      <header>
        <b>{name}</b>
        <Pick label={['Move to', 'Verschieben nach']} value={area} options={AREAS} onChoose={(to) => act('pivot.moveField', { field: name, from: area, to })} />
        <button type="button" className="ac-icon-button" aria-label={say([`Remove ${name}`, `${name} entfernen`])} onClick={() => act('pivot.removeField', { field: name, area })}>
          <X size={14} aria-hidden />
        </button>
      </header>
      {area === 'values' ? (
        <div className="line">
          <Pick label={['Summarise by', 'Zusammenfassen nach']} value={held.func ?? 'sum'} options={FUNCTIONS} onChoose={(func) => act('pivot.valueSettings', { field: name, func })} />
          <Pick label={['Show values as', 'Werte anzeigen als']} value={held.showAs ?? 'normal'} options={SHOWN} onChoose={(showAs) => act('pivot.valueSettings', { field: name, showAs })} />
        </div>
      ) : area === 'filters' ? (
        <Pick label={['Show', 'Anzeigen']} value={held.selected?.[0] ?? ''} options={[['', ['(All)', '(Alle)']], ...(known?.samples ?? []).map((item) => [item, [item, item]] as const)]} onChoose={(item) => act('pivot.filter', { field, selected: item ? [item] : null })} />
      ) : (
        <div className="line">
          <Pick label={['Sort', 'Sortieren']} value={held.sort ?? 'asc'} options={SORTS} onChoose={(order) => act('pivot.sort', { field, order })} />
          {known?.date ? <Pick label={['Group', 'Gruppieren']} value={held.group ?? 'none'} options={GROUPS} onChoose={(by) => act('pivot.group', { field, by })} /> : null}
        </div>
      )}
    </li>
  )
}

export function Fields({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { session, state, readOnly } = model
  const [report, setReport] = useState<Report | null>(null)
  const { revision } = state.view
  const pivot = state.status.pivot?.name
  useEffect(() => void session.ask<Report>('pivot.fields').then(setReport), [session, revision, pivot])
  const act = (id: string, params: object) => void session.run(id, { ...params, replace: true })
  const drop = (to: Area) => (event: DragEvent) => {
    event.preventDefault()
    const { field, from } = JSON.parse(event.dataTransfer.getData('text/plain') || '{}') as { field?: string; from?: Area }
    if (field) act(from ? 'pivot.moveField' : 'pivot.addField', from ? { field, from, to } : { field, area: to })
  }
  if (!pivot || !report) {
    return (
      <Pane words={['PivotTable fields', 'PivotTable-Felder']} onClose={onClose}>
        <p className="soft">{say(['Select a cell in a PivotTable.', 'Wähle eine Zelle in einer PivotTable.'])}</p>
      </Pane>
    )
  }
  return (
    <Pane words={['PivotTable fields', 'PivotTable-Felder']} onClose={onClose}>
      <ul className="fields">
        {report.fields.map(({ name, numeric, areas }) => (
          <li key={name} draggable={!readOnly} onDragStart={(event) => event.dataTransfer.setData('text/plain', JSON.stringify({ field: name }))}>
            <label className="check">
              <input type="checkbox" className="ac-checkbox" checked={areas.length > 0} disabled={readOnly} onChange={() => (areas.length ? act('pivot.removeField', { field: name }) : act('pivot.addField', { field: name, area: numeric ? 'values' : 'rows' }))} />
              <span>{name}</span>
            </label>
          </li>
        ))}
      </ul>
      {readOnly
        ? null
        : AREAS.map(([area, words]) => (
            <section key={area} className="area" onDragOver={(event) => event.preventDefault()} onDrop={drop(area)}>
              <h3>{say(words)}</h3>
              <ul>
                {report[area].map((held) => (
                  <Item key={held.name ?? held.field} area={area} held={held} report={report} act={act} />
                ))}
              </ul>
              {report[area].length ? null : <p className="soft">{say(['Drag a field here', 'Feld hierher ziehen'])}</p>}
            </section>
          ))}
    </Pane>
  )
}
