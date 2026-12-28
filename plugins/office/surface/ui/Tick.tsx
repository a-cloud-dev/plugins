import { useWords, type Words } from '../core/words.ts'

export function Tick({ words, on, onChange }: { words: Words; on: boolean; onChange: (on: boolean) => void }) {
  const say = useWords()
  return (
    <label className="tick">
      <input type="checkbox" className="ac-checkbox" checked={on} onChange={(event) => onChange(event.currentTarget.checked)} />
      <span>{say(words)}</span>
    </label>
  )
}
