import { useState } from 'react'
import { useWords } from '../core/words.ts'

export function Reply({ onSend }: { onSend: (text: string) => void }) {
  const say = useWords()
  const [text, setText] = useState('')
  return (
    <form
      className="reply"
      onSubmit={(event) => {
        event.preventDefault()
        if (!text.trim()) return
        onSend(text)
        setText('')
      }}
    >
      <input value={text} placeholder={say(['Reply', 'Antworten'])} aria-label={say(['Reply', 'Antworten'])} onChange={(event) => setText(event.currentTarget.value)} />
    </form>
  )
}
