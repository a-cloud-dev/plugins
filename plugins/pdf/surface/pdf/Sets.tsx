import { useState, type KeyboardEvent } from 'react'
import { useWords } from '../core/words.ts'
import { MOST_SETS, type Sets } from './habits.ts'

export function SetPicker({ sets: { sets, chosen, take, save, remove } }: { sets: Sets }) {
  const say = useWords()
  const [name, setName] = useState<string | null>(null)
  const isFull = sets.length >= MOST_SETS && !sets.some((held) => held.name === name?.trim())
  const finish = () => {
    if (!name?.trim() || isFull) return
    save(name.trim())
    setName(null)
  }
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== 'Enter' && event.key !== 'Escape') return
    event.preventDefault()
    event.stopPropagation()
    if (event.key === 'Enter') finish()
    else setName(null)
  }
  return (
    <>
      {sets.length > 0 ? (
        <label className="whole">
          <span>{say(['Saved settings', 'Gespeicherte Einstellungen'])}</span>
          <select className="ac-field" value={chosen} onChange={(event) => take(event.currentTarget.value)}>
            <option value="">{say(['None of them', 'Keine davon'])}</option>
            {sets.map((held) => (
              <option key={held.name}>{held.name}</option>
            ))}
          </select>
        </label>
      ) : null}
      {name === null ? null : (
        <label className="whole">
          <span>{say(['Name for these settings', 'Name für diese Einstellungen'])}</span>
          <input className="ac-field" autoFocus maxLength={60} value={name} onKeyDown={onKeyDown} onChange={(event) => setName(event.currentTarget.value)} />
        </label>
      )}
      <div className="whole tools">
        <button type="button" className="ac-button ac-compact" disabled={name !== null && (!name.trim() || isFull)} onClick={() => (name === null ? setName(chosen) : finish())}>
          {name === null ? say(['Save these settings', 'Diese Einstellungen speichern']) : say(['Save', 'Speichern'])}
        </button>
        {name === null && chosen ? (
          <button type="button" className="ac-button ac-compact" onClick={() => remove(chosen)}>
            {say(['Delete saved settings', 'Gespeicherte Einstellungen löschen'])}
          </button>
        ) : null}
        {isFull ? <span role="status">{say([`At most ${MOST_SETS} can be saved.`, `Höchstens ${MOST_SETS} lassen sich speichern.`])}</span> : null}
      </div>
    </>
  )
}
