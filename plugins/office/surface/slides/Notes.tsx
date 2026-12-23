import { useEffect, useRef, useState } from 'react'
import { useWords } from '../core/words.ts'
import type { Model } from './model.ts'

const PAUSE_MS = 200

export function Notes({ model }: { model: Model }) {
  const say = useWords()
  const { session, state, readOnly } = model
  const { slide } = state.view
  const { notes } = state.status
  const [text, setText] = useState(notes)
  const waiting = useRef<{ timer: ReturnType<typeof setTimeout>; send: () => void } | null>(null)
  useEffect(() => void (waiting.current ?? setText(notes)), [notes, slide])
  const flush = () => {
    if (!waiting.current) return
    clearTimeout(waiting.current.timer)
    waiting.current.send()
    waiting.current = null
  }
  useEffect(() => flush, [slide])
  const write = (next: string) => {
    setText(next)
    if (waiting.current) clearTimeout(waiting.current.timer)
    const send = () => void session.run('slide.notes', { text: next, index: slide, coalesce: true })
    waiting.current = { send, timer: setTimeout(flush, PAUSE_MS) }
  }
  return (
    <label className="notes">
      <span className="spoken">{say(['Notes for this slide', 'Notizen zu dieser Folie'])}</span>
      <textarea value={text} readOnly={readOnly} placeholder={say(['Click to add notes', 'Klicken, um Notizen hinzuzufügen'])} onChange={(event) => write(event.currentTarget.value)} onBlur={flush} />
    </label>
  )
}
