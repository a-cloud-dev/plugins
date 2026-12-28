import { useWords, type Words } from '../core/words.ts'

type Props<Key extends string> = { ticks: readonly (readonly [Key, Words])[]; values: Readonly<Record<Key, boolean>>; onTick: (key: Key, on: boolean) => void }

export function Ticks<Key extends string>({ ticks, values, onTick }: Props<Key>) {
  const say = useWords()
  return ticks.map(([key, words]) => (
    <label key={key} className="check">
      <input type="checkbox" className="ac-checkbox" checked={values[key]} onChange={(event) => onTick(key, event.currentTarget.checked)} />
      <span>{say(words)}</span>
    </label>
  ))
}
