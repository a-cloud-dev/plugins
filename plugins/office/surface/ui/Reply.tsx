import { useState } from 'react'
import { useWords } from '../core/words.ts'
import { Form } from './Form.tsx'

export function Reply({ onSend }: { onSend: (text: string) => void }) {
  const say = useWords()
  const [text, setText] = useState('')
  return (
    <Form
      className="reply"
      onSend={() => {
        if (!text.trim()) return
        onSend(text)
        setText('')
      }}
    >
      <input className="ac-field" value={text} placeholder={say(['Reply', 'Antworten'])} aria-label={say(['Reply', 'Antworten'])} onChange={(event) => setText(event.currentTarget.value)} />
    </Form>
  )
}
