import { useEffect, useRef, useState } from 'react'
import { useSought } from '../../core/sought.ts'
import { useWords, type Words } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Model } from '../model.ts'
import { sheetPrefix } from '../names.ts'
import { Form } from '../../ui/Form.tsx'

type Hit = { cell: string; sheet: string; value: string }
type Props = { model: Model; replacing: boolean; onReplacing: () => void; onClose: () => void }

const MOST = 200
const WITHIN: readonly (readonly [string, Words])[] = [
  ['sheet', ['This sheet', 'Dieses Blatt']],
  ['workbook', ['Whole workbook', 'Ganze Arbeitsmappe']],
  ['selection', ['Selection', 'Auswahl']],
]
const TICKS: readonly (readonly ['matchCase' | 'wholeCell' | 'formulas', Words])[] = [
  ['matchCase', ['Match case', 'Groß-/Kleinschreibung beachten']],
  ['wholeCell', ['Whole cell', 'Gesamten Zellinhalt vergleichen']],
  ['formulas', ['Search in formulas', 'In Formeln suchen']],
]

function useHits({ session, state }: Model) {
  const [what, setWhat] = useState('')
  useSought(setWhat)
  const [options, setOptions] = useState({ matchCase: false, wholeCell: false, formulas: false, within: 'sheet' })
  const [found, setFound] = useState<{ count: number; results: readonly Hit[] } | null>(null)
  const { formulas, ...rest } = options
  const query = { what, ...rest, lookIn: formulas ? 'formulas' : 'values' }
  const { revision } = state.view
  useEffect(() => {
    if (!what) return setFound(null)
    const timer = setTimeout(() => void session.ask<{ count: number; results: Hit[] }>('edit.find', { ...query, all: true }).then((held) => setFound(held ?? { count: 0, results: [] })), 180)
    return () => clearTimeout(timer)
  }, [what, options, session, revision])
  useEffect(() => {
    if (what) session.sought = query
  }, [what, options, session])
  return { what, setWhat, options, setOptions, found, query }
}

export function Find({ model, replacing, onReplacing, onClose }: Props) {
  const say = useWords()
  const { session, readOnly } = model
  const field = useRef<HTMLInputElement>(null)
  const { what, setWhat, options, setOptions, found, query } = useHits(model)
  const [replacement, setReplacement] = useState('')
  useEffect(() => field.current?.focus(), [replacing])
  const next = () => what && void session.run('edit.find', query).then((hit) => hit === null && model.tell(['Nothing found.', 'Nichts gefunden.']))
  const replace = async (all: boolean) => {
    const done = (await session.run('edit.replace', { ...query, with: replacement, all })) as { replaced: number } | undefined
    if (done && all) model.tell([`${done.replaced} replaced.`, `${done.replaced} ersetzt.`])
    if (done && !all) await session.run('edit.find', query)
  }
  return (
    <Pane words={replacing ? ['Find and replace', 'Suchen und Ersetzen'] : ['Find', 'Suchen']} onClose={onClose}>
      <Form
        onSend={() => {
          next()
        }}
      >
        <label>
          <span>{say(['Find', 'Suchen nach'])}</span>
          <input ref={field} type="search" value={what} onChange={(event) => setWhat(event.currentTarget.value)} />
        </label>
        <label>
          <span>{say(['Search in', 'Durchsuchen'])}</span>
          <select value={options.within} onChange={(event) => setOptions({ ...options, within: event.currentTarget.value })}>
            {WITHIN.map(([key, words]) => (
              <option key={key} value={key}>
                {say(words)}
              </option>
            ))}
          </select>
        </label>
        {TICKS.map(([key, words]) => (
          <label key={key} className="check">
            <input type="checkbox" checked={options[key]} onChange={(event) => setOptions({ ...options, [key]: event.currentTarget.checked })} />
            <span>{say(words)}</span>
          </label>
        ))}
        <div className="line">
          <output>{found ? say([`${found.count} found`, `${found.count} gefunden`]) : ''}</output>
          <button type="submit" disabled={!what || found?.count === 0}>
            {say(['Next', 'Weitersuchen'])}
          </button>
        </div>
      </Form>
      {readOnly ? null : replacing ? (
        <div className="replace">
          <label>
            <span>{say(['Replace with', 'Ersetzen durch'])}</span>
            <input value={replacement} onChange={(event) => setReplacement(event.currentTarget.value)} />
          </label>
          <div className="line">
            <button type="button" disabled={!found?.count} onClick={() => void replace(false)}>
              {say(['Replace', 'Ersetzen'])}
            </button>
            <button type="button" disabled={!found?.count} onClick={() => void replace(true)}>
              {say(['Replace all', 'Alle ersetzen'])}
            </button>
          </div>
        </div>
      ) : (
        <button type="button" className="link" onClick={onReplacing}>
          {say(['Replace…', 'Ersetzen …'])}
        </button>
      )}
      {found?.results.length ? (
        <ul className="choices">
          {found.results.slice(0, MOST).map(({ cell, sheet, value }) => (
            <li key={`${sheet}!${cell}`}>
              <button type="button" className="entry" onClick={() => void session.run('edit.goTo', { reference: `${sheetPrefix(sheet)}${cell}` })}>
                <b>{options.within === 'workbook' ? `${sheet} ${cell}` : cell}</b>
                <span>{value}</span>
              </button>
            </li>
          ))}
        </ul>
      ) : null}
    </Pane>
  )
}
