import { useWords } from '../core/words.ts'

type Props = { value: string; isReady: boolean; onValue: (value: string) => void; onReplace: (all: boolean) => void }

export function Replacing({ value, isReady, onValue, onReplace }: Props) {
  const say = useWords()
  return (
    <div className="replace">
      <label>
        <span>{say(['Replace with', 'Ersetzen durch'])}</span>
        <input className="ac-field" value={value} onChange={(event) => onValue(event.currentTarget.value)} />
      </label>
      <div className="line">
        <button type="button" className="ac-button" disabled={!isReady} onClick={() => onReplace(false)}>
          {say(['Replace', 'Ersetzen'])}
        </button>
        <button type="button" className="ac-button" disabled={!isReady} onClick={() => onReplace(true)}>
          {say(['Replace all', 'Alle ersetzen'])}
        </button>
      </div>
    </div>
  )
}
