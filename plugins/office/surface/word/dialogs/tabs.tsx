import { Plus, X } from 'lucide-react'
import { useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { fromShown, toShown } from '../../ui/units.ts'
import { KINDS } from '../ruler/Stop.tsx'
import { POINTS_PER_CM } from '../ruler/ticks.ts'
import type { TabLeader, TabStop } from '../session.ts'
import { send, type Make } from './send.ts'

const LEADERS: readonly (readonly [TabLeader, Words])[] = [
  ['none', ['None', 'Ohne']],
  ['dot', ['Dots …….', 'Punkte …….']],
  ['hyphen', ['Dashes -----', 'Striche -----']],
  ['underscore', ['Line ____', 'Linie ____']],
  ['middleDot', ['Raised dots ·····', 'Hohe Punkte ·····']],
]

function Position({ value, label, onChange }: { value: number; label: string; onChange: (value: number) => void }) {
  const [text, setText] = useState(toShown(value, 'length'))
  const typed = (next: string) => {
    setText(next)
    const read = fromShown(next, 'length')
    if (read !== null) onChange(read)
  }
  return <input type="text" className="ac-field" inputMode="decimal" aria-label={label} value={text} onChange={(event) => typed(event.currentTarget.value)} />
}

function Stops({ held, onChange }: { held: readonly TabStop[]; onChange: (stops: TabStop[]) => void }) {
  const say = useWords()
  const [rows, setRows] = useState(() => held.map((stop, key) => ({ stop, key })))
  const change = (next: typeof rows) => {
    setRows(next)
    onChange(next.map(({ stop }) => stop))
  }
  const put = (key: number, part: Partial<TabStop>) => change(rows.map((row) => (row.key === key ? { ...row, stop: { ...row.stop, ...part } } : row)))
  const add = () => change([...rows, { key: Math.max(-1, ...rows.map(({ key }) => key)) + 1, stop: { pos: (Math.floor(Math.max(0, ...rows.map(({ stop }) => stop.pos)) / POINTS_PER_CM / 2) + 1) * 2 * POINTS_PER_CM, align: 'left', leader: 'none' } }])
  return (
    <div className="stops">
      {rows.length ? <p aria-hidden>{[['Position (cm)', 'Position (cm)'], ['Alignment', 'Ausrichtung'], ['Leader', 'Füllzeichen']].map(([en = '', de = '']) => <span key={en}>{say([en, de])}</span>)}</p> : <p className="none">{say(['No tab stops yet. The tab key goes on in even steps.', 'Noch keine Tabstopps. Die Tabulatortaste geht in gleichen Schritten weiter.'])}</p>}
      {rows.map(({ key, stop }) => (
        <div key={key} role="group" aria-label={say([`Tab stop at ${toShown(stop.pos, 'length')} cm`, `Tabstopp bei ${toShown(stop.pos, 'length')} cm`])}>
          <Position value={stop.pos} label={say(['Position in cm', 'Position in cm'])} onChange={(pos) => put(key, { pos })} />
          <select className="ac-field" aria-label={say(['Alignment', 'Ausrichtung'])} value={stop.align} onChange={(event) => put(key, { align: event.currentTarget.value as TabStop['align'] })}>
            {KINDS.map(([kind, words]) => <option key={kind} value={kind}>{say(words)}</option>)}
          </select>
          <select className="ac-field" aria-label={say(['Leader', 'Füllzeichen'])} value={stop.leader} onChange={(event) => put(key, { leader: event.currentTarget.value as TabLeader })}>
            {LEADERS.map(([leader, words]) => <option key={leader} value={leader}>{say(words)}</option>)}
          </select>
          <button type="button" className="ac-icon-button" aria-label={say(['Remove', 'Entfernen'])} title={say(['Remove', 'Entfernen'])} onClick={() => change(rows.filter((row) => row.key !== key))}>
            <X size={14} aria-hidden />
          </button>
        </div>
      ))}
      <button type="button" className="link" onClick={add}>
        <Plus size={14} aria-hidden />
        {say(['Add a tab stop', 'Tabstopp hinzufügen'])}
      </button>
    </div>
  )
}

const tabs: Make = (model) => {
  const held = model.state.status.paragraph?.tabs ?? []
  return {
    words: ['Tab stops', 'Tabstopps'],
    start: { stops: JSON.stringify(held) },
    fields: [{ key: 'stops', words: ['Tab stops', 'Tabstopps'], type: 'own', draw: (value, onChange) => <Stops held={JSON.parse(String(value)) as TabStop[]} onChange={(next) => onChange(JSON.stringify(next))} /> }],
    done: ({ stops }, changed) => (changed.size ? send(model, 'para.tabs', { clearAll: true, set: JSON.parse(String(stops)) }) : Promise.resolve(null)),
  }
}

export const tabDialogs: Readonly<Record<string, Make>> = { tabs }
