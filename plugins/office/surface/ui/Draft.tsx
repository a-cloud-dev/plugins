import { useEffect, useRef, useState } from 'react'
import { useWords } from '../core/words.ts'
import { useHost } from './Control.tsx'
import { Form } from './Form.tsx'

type Props = { text: string; onChange: (text: string | null) => void; onSend: (text: string) => Promise<string | null> }

export function Draft({ text, onChange, onSend }: Props) {
  const say = useWords()
  const { back } = useHost()
  const field = useRef<HTMLTextAreaElement>(null)
  const [error, setError] = useState<string | null>(null)
  const [isSending, setSending] = useState(false)
  useEffect(() => field.current?.focus(), [])
  const leave = () => {
    onChange(null)
    back()
  }
  const send = async () => {
    if (!text.trim() || isSending) return
    setSending(true)
    const refused = await onSend(text.trim()).finally(() => setSending(false))
    if (refused) return setError(refused)
    leave()
  }
  return (
    <Form className="draft" onSend={() => void send()}>
      <textarea
        ref={field}
        rows={3}
        value={text}
        readOnly={isSending}
        aria-label={say(['New comment', 'Neuer Kommentar'])}
        placeholder={say(['Comment on the selection', 'Kommentar zur Auswahl'])}
        onChange={(event) => onChange(event.currentTarget.value)}
        onKeyDown={(event) => {
          if (event.key !== 'Enter' || !(event.ctrlKey || event.metaKey)) return
          event.preventDefault()
          event.stopPropagation()
          void send()
        }}
      />
      {error ? <p role="alert">{error}</p> : null}
      <footer>
        <button type="button" onClick={leave}>
          {say(['Cancel', 'Abbrechen'])}
        </button>
        <button type="submit" className="filled" disabled={!text.trim() || isSending}>
          {say(['Comment', 'Kommentieren'])}
        </button>
      </footer>
    </Form>
  )
}
