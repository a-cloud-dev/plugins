import { useEffect, useRef, type ReactNode } from 'react'
import { useWords, type Words } from '../core/words.ts'

export type Aim = { at: string; round: number }

export const aimed = (at: string, before: Aim | null): Aim => ({ at, round: (before?.round ?? 0) + 1 })

export function Folds({ aim, children }: { aim: Aim | null; children: ReactNode }) {
  const list = useRef<HTMLDivElement>(null)
  useEffect(() => {
    const part = aim && list.current?.querySelector<HTMLDetailsElement>(`[data-part=${aim.at}]`)
    if (!part) return
    part.open = true
    part.scrollIntoView({ block: 'nearest' })
    const field = part.querySelector('input')
    field?.focus({ preventScroll: true })
    field?.select()
  }, [aim])
  return (
    <div ref={list} className="folds">
      {children}
    </div>
  )
}

type Fold = { words: Words; part?: string; open?: boolean; children: ReactNode }

export function Section({ words, part, open = true, children }: Fold) {
  const say = useWords()
  return (
    <details className="fold" data-part={part} open={open}>
      <summary>{say(words)}</summary>
      <div>{children}</div>
    </details>
  )
}

export function Picked({ words, value, options, long, onChoose }: { words: Words; long?: boolean; value: string; options: readonly (readonly [string, Words])[]; onChoose: (value: string) => void }) {
  const say = useWords()
  return (
    <label className={long ? 'asked' : 'line'}>
      <span>{say(words)}</span>
      <select className="ac-field" value={value} onChange={(event) => onChoose(event.currentTarget.value)}>
        {options.some(([key]) => key === value) ? null : <option value={value} />}
        {options.map(([key, name]) => (
          <option key={key} value={key}>
            {say(name)}
          </option>
        ))}
      </select>
    </label>
  )
}

export function Label({ words }: { words: Words }) {
  return <span>{useWords()(words)}</span>
}
