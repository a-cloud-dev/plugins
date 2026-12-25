import { useEffect, useRef, type ReactNode } from 'react'
import { useWords, type Words } from '../../core/words.ts'

type Props = { done: number; all: number; words: Words; children?: ReactNode; onStop: () => void }

export function Running({ done, all, words, children, onStop }: Props) {
  const say = useWords()
  const stop = useRef<HTMLButtonElement>(null)
  useEffect(() => stop.current?.focus(), [])
  const at = Math.min(done + 1, all)
  return (
    <div className="running">
      <p role="status">{say([`Page ${at} of ${all}`, `Seite ${at} von ${all}`])}</p>
      <progress max={all} value={done > 0 ? done : undefined} aria-label={say(words)} />
      <button ref={stop} type="button" onClick={onStop}>
        {say(['Stop', 'Anhalten'])}
      </button>
      {children}
    </div>
  )
}
