import { useEffect, useRef, useState } from 'react'
import { useWords, type Words } from '../core/words.ts'

const PAUSE_MS = 800

type Props = { words: Words; value: string; long?: boolean; readOnly: boolean; onChoose: (text: string) => Promise<unknown> }

export function Typed({ words, value, long, readOnly, onChoose }: Props) {
  const say = useWords()
  const [text, setText] = useState<string | null>(null)
  const kept = useRef<string | null>(null)
  const keep = async () => {
    if (text === null || text === (kept.current ?? value)) return
    kept.current = text
    await onChoose(text)
  }
  const leave = async () => {
    await keep()
    kept.current = null
    setText((now) => (now === text ? null : now))
  }
  useEffect(() => {
    if (text === null) return
    const pause = setTimeout(() => void keep(), PAUSE_MS)
    const command = (event: KeyboardEvent) => (event.ctrlKey || event.metaKey) && void keep()
    addEventListener('keydown', command, true)
    return () => {
      clearTimeout(pause)
      removeEventListener('keydown', command, true)
    }
  }, [text])
  const Field = long ? 'textarea' : 'input'
  return (
    <label className="asked">
      <span>{say(words)}</span>
      <Field
        className="ac-field"
        rows={long ? 5 : undefined}
        value={text ?? value}
        readOnly={readOnly}
        onChange={(event) => setText(event.currentTarget.value)}
        onBlur={() => void leave()}
        onKeyDown={(event) => {
          if (event.key === 'Escape') event.currentTarget.blur()
          else event.stopPropagation()
          if (event.key === 'Enter' && !long && !event.nativeEvent.isComposing) void keep()
        }}
      />
    </label>
  )
}
