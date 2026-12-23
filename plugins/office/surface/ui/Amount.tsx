import { useEffect, useState } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { useHost } from './Control.tsx'
import { fromShown, toShown, unitWords, type Unit } from './units.ts'

type Props = { words: Words; value: number; unit: Unit; step: number; least: number; id?: string; onChoose: (value: number) => void }

export function Amount({ words, value, unit, step, least, id = 'ui.amount', onChoose }: Props) {
  const say = useWords()
  const host = useHost()
  const [text, setText] = useState(toShown(value, unit))
  useEffect(() => setText(toShown(value, unit)), [value, unit])
  const choose = (typed: string) => {
    const next = fromShown(typed, unit)
    if (next === null) return setText(toShown(value, unit))
    if (Math.abs(next - value) > 0.01) onChoose(Math.max(least, next))
  }
  const stepped = (by: number) => {
    const next = fromShown(String(Math.round(((fromShown(text, 'plain') ?? 0) + by * step) * 100) / 100), unit) ?? 0
    setText(toShown(Math.max(least, next), unit))
    onChoose(Math.max(least, next))
  }
  return (
    <label className="amount">
      <span>{say(words)}</span>
      <input
        role="spinbutton"
        inputMode="decimal"
        aria-valuenow={value}
        disabled={host.off(id)}
        value={text}
        onChange={(event) => setText(event.currentTarget.value)}
        onBlur={(event) => choose(event.currentTarget.value)}
        onKeyDown={(event) => {
          event.stopPropagation()
          if (event.key === 'Enter') choose(event.currentTarget.value)
          if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return
          event.preventDefault()
          stepped(event.key === 'ArrowUp' ? 1 : -1)
        }}
      />
      <i>{say(unitWords(unit))}</i>
    </label>
  )
}
