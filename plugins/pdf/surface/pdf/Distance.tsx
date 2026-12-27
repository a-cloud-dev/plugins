import type { ReactNode } from 'react'
import { useWords, type Words } from '../core/words.ts'

const POINTS = 72 / 25.4

export function Distance({ words, points, least, onChange }: { words: Words; points: number; least?: number; onChange: (points: number) => void }) {
  const say = useWords()
  return (
    <label>
      <span>{say(words)}</span>
      <input type="number" className="ac-field" min={least} max={500} defaultValue={Math.round(points / POINTS)} onChange={({ currentTarget: { value } }) => onChange(Math.max(least ?? -Infinity, Number(value) || 0) * POINTS)} />
    </label>
  )
}

export function MoreSettings({ children }: { children: ReactNode }) {
  const say = useWords()
  return (
    <details className="whole">
      <summary>{say(['More settings', 'Weitere Einstellungen'])}</summary>
      <div className="entries">{children}</div>
    </details>
  )
}
