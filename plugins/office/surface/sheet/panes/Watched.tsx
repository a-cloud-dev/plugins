import { Plus, Trash2 } from 'lucide-react'
import { useCallback, useEffect, useState } from 'react'
import { useWords } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Model } from '../model.ts'

type Watch = { cell: string; value: string | null; formula: string | null }

export function Watched({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { session, state, readOnly } = model
  const [cells, setCells] = useState<readonly Watch[]>([])
  const { revision, cell, sheet, sheets } = state.view
  const ask = useCallback((change = {}) => session.ask<Watch[]>('formulas.watchWindow', change).then((held) => setCells(held ?? [])), [session])
  useEffect(() => void ask(), [ask, revision])
  const here = `'${(sheets[sheet]?.name ?? '').replaceAll("'", "''")}'!${cell.name}`
  const change = async (part: Record<string, string>) => {
    await session.run('formulas.watchWindow', part)
    await ask()
  }
  return (
    <Pane words={['Watch window', 'Überwachungsfenster']} onClose={onClose}>
      {readOnly ? null : (
        <button type="button" className="ac-button" onClick={() => void change({ add: here })}>
          <Plus size={15} aria-hidden /> {say([`Watch ${cell.name}`, `${cell.name} überwachen`])}
        </button>
      )}
      {cells.length === 0 ? <p className="soft">{say(['Keep an eye on a cell while you change others, even on another sheet.', 'Behalte eine Zelle im Blick, während du andere änderst, auch auf einem anderen Blatt.'])}</p> : null}
      <ul>
        {cells.map((held) => (
          <li key={held.cell} className="held">
            <button type="button" className="jump" onClick={() => void session.run('edit.goTo', { reference: held.cell }).then(model.focus)}>
              <b>{held.value || '–'}</b>
              <span>{held.cell.replace(/^'(.*)'!/, '$1!')}</span>
              {held.formula ? <span>{held.formula}</span> : null}
            </button>
            {readOnly ? null : (
              <button type="button" className="ac-icon-button" aria-label={say([`Stop watching ${held.cell}`, `${held.cell} nicht mehr überwachen`])} onClick={() => void change({ remove: held.cell })}>
                <Trash2 size={15} aria-hidden />
              </button>
            )}
          </li>
        ))}
      </ul>
    </Pane>
  )
}
