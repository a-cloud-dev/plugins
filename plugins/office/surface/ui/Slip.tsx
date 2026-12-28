import { useWords, type Words } from '../core/words.ts'

type Props = {
  word: string
  about: Words
  guesses: readonly string[]
  onTake: (word: string) => void
  onSkip: () => void
  onIgnore: () => void
  onLearn: () => void
}

export const UNKNOWN: Words = ['Not in the dictionary', 'Nicht im Wörterbuch']

export function Slip({ word, about, guesses, onTake, onSkip, onIgnore, onLearn }: Props) {
  const say = useWords()
  return (
    <>
      <p>
        <span className="soft">{say(about)}</span>
        <br />
        <b className="wrong">{word}</b>
      </p>
      <ul className="choices">
        {guesses.map((text) => (
          <li key={text}>
            <button type="button" className="entry" onClick={() => onTake(text)}>
              <span>{text}</span>
            </button>
          </li>
        ))}
      </ul>
      <div className="line">
        <button type="button" className="ac-button" onClick={onSkip}>
          {say(['Skip', 'Überspringen'])}
        </button>
        <button type="button" className="ac-button" onClick={onIgnore}>
          {say(['Ignore all', 'Alle ignorieren'])}
        </button>
        <button type="button" className="ac-button" onClick={onLearn}>
          {say(['Add', 'Hinzufügen'])}
        </button>
      </div>
    </>
  )
}
