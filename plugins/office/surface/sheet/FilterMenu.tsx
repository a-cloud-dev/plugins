import { ArrowDownAZ, ArrowUpAZ, Filter, FilterX } from 'lucide-react'
import { useEffect, useMemo, useState, type RefObject } from 'react'
import { useWords } from '../core/words.ts'
import { Popup } from '../ui/Popup.tsx'
import { letters } from './names.ts'
import type { Model } from './model.ts'

type Choices = { choices: readonly (readonly [label: string | null, on: boolean])[]; more: boolean }

const SHOWN = 400

export function FilterMenu({ model, col, anchor, onClose }: { model: Model; col: number; anchor: RefObject<HTMLElement | null>; onClose: () => void }) {
  const say = useWords()
  const { session } = model
  const [held, setHeld] = useState<Choices | null>(null)
  const [checked, setChecked] = useState<readonly boolean[]>([])
  const [wanted, setWanted] = useState('')
  useEffect(
    () =>
      void session.engine.call<Choices>('choices', col).then((found) => {
        setHeld(found)
        setChecked(found.choices.map(([, on]) => on))
      }),
    [session, col],
  )
  const label = (text: string | null) => text ?? say(['(Blanks)', '(Leere)'])
  const listed = useMemo(() => (held?.choices ?? []).flatMap(([text], index) => (label(text).toLowerCase().includes(wanted.toLowerCase()) ? [{ text: label(text), index }] : [])), [held, wanted])
  const all = listed.every(({ index }) => checked[index])
  const act = (id: string, params: object) => {
    onClose()
    void session.run(id, { ...params })
  }
  const apply = () => act('surface.choose', { column: col, checked: wanted ? checked.map((on, index) => on && listed.some((item) => item.index === index)) : checked })
  const set = (indexes: readonly number[], on: boolean) => setChecked(checked.map((was, index) => (indexes.includes(index) ? on : was)))
  const column = letters(col)
  if (!held) return null
  return (
    <Popup anchor={anchor} label={say(['Filter', 'Filter'])} role="dialog" onClose={onClose}>
      <div className="filter-menu">
        <button type="button" className="entry" onClick={() => act('data.sortAscending', { column })}>
          <ArrowDownAZ size={16} aria-hidden /> <span>{say(['Sort ascending', 'Aufsteigend sortieren'])}</span>
        </button>
        <button type="button" className="entry" onClick={() => act('data.sortDescending', { column })}>
          <ArrowUpAZ size={16} aria-hidden /> <span>{say(['Sort descending', 'Absteigend sortieren'])}</span>
        </button>
        <hr />
        <button type="button" className="entry" disabled={held.choices.every(([, on]) => on)} onClick={() => act('data.filterBy', { column, clear: true })}>
          <FilterX size={16} aria-hidden /> <span>{say(['Clear this filter', 'Diesen Filter löschen'])}</span>
        </button>
        <button type="button" className="entry" onClick={() => (onClose(), model.run({ id: 'ui.filterRule', params: { column }, words: ['Custom filter', 'Eigener Filter'] }))}>
          <Filter size={16} aria-hidden /> <span>{say(['Custom filter…', 'Eigener Filter …'])}</span>
        </button>
        <hr />
        <input type="search" className="ac-field" value={wanted} placeholder={say(['Search', 'Suchen'])} aria-label={say(['Search the values', 'Werte durchsuchen'])} onChange={(event) => setWanted(event.currentTarget.value)} onKeyDown={(event) => event.key === 'Enter' && apply()} />
        <ul>
          <li>
            <label>
              <input type="checkbox" className="ac-checkbox" checked={all} onChange={(event) => set(listed.map(({ index }) => index), event.currentTarget.checked)} />
              {wanted ? say(['(All found)', '(Alle gefundenen)']) : say(['(Select all)', '(Alles auswählen)'])}
            </label>
          </li>
          {listed.slice(0, SHOWN).map(({ text, index }) => (
            <li key={index}>
              <label>
                <input type="checkbox" className="ac-checkbox" checked={checked[index] ?? false} onChange={(event) => set([index], event.currentTarget.checked)} />
                {text}
              </label>
            </li>
          ))}
        </ul>
        {listed.length > SHOWN || held.more ? <p className="soft">{say(['Search to see more values', 'Weitere Werte über die Suche'])}</p> : null}
        <footer>
          <button type="button" className="ac-button" onClick={onClose}>
            {say(['Cancel', 'Abbrechen'])}
          </button>
          <button type="button" className="ac-button ac-filled" disabled={!checked.some(Boolean)} onClick={apply}>
            {say(['Apply', 'Anwenden'])}
          </button>
        </footer>
      </div>
    </Popup>
  )
}
