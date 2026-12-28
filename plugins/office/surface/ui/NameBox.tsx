import { useRef, useState } from 'react'
import { useFollowed } from '../core/followed.ts'
import { useWords, type Words } from '../core/words.ts'
import { useHost } from './Control.tsx'

type Props = { words: Words; value: string; id: string; onChoose: (value: string) => void }

export function NameBox({ words, value, id, onChoose }: Props) {
  const say = useWords()
  const host = useHost()
  const [writing, setWriting] = useState(false)
  const [text, setText] = useFollowed(value, value, writing)
  const leaving = useRef(false)
  const choose = () => {
    const typed = leaving.current ? '' : text.trim()
    leaving.current = false
    setWriting(false)
    setText(value)
    if (typed && typed !== value) onChoose(typed)
  }
  return (
    <label className="name-box">
      <span>{say(words)}</span>
      <input
        className="ac-field"
        value={text}
        disabled={host.off(id)}
        onChange={(event) => (setWriting(true), setText(event.currentTarget.value))}
        onBlur={choose}
        onKeyDown={(event) => {
          event.stopPropagation()
          if (event.key !== 'Enter' && event.key !== 'Escape') return
          event.preventDefault()
          leaving.current = event.key === 'Escape'
          host.back()
        }}
      />
    </label>
  )
}
