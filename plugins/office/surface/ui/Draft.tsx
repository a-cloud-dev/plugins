import { useEffect, useRef, useState } from 'react'
import { useWords } from '../core/words.ts'
import { useHost } from './Control.tsx'
import { Form } from './Form.tsx'

type Props = { text: string; isReply?: boolean; isGone: boolean; onChange: (text: string | null) => void; onHere: () => void; onSend: (text: string) => Promise<string | null> }

export function toEnd(field: HTMLTextAreaElement | null): void {
  field?.focus({ preventScroll: true })
  field?.setSelectionRange(field.value.length, field.value.length)
}

export function Draft({ text, isReply = false, isGone, onChange, onHere, onSend }: Props) {
  const say = useWords()
  const { back } = useHost()
  const field = useRef<HTMLTextAreaElement>(null)
  const [error, setError] = useState<string | null>(null)
  const [isSending, setSending] = useState(false)
  useEffect(() => toEnd(field.current), [])
  const leave = () => {
    onChange(null)
    back()
  }
  const send = async () => {
    if (!text.trim() || isSending || isGone) return
    setSending(true)
    const refused = await onSend(text.trim()).finally(() => setSending(false))
    if (refused) return setError(refused)
    leave()
  }
  return (
    <Form className="draft" onSend={() => void send()}>
      <textarea
        className="ac-field"
        ref={field}
        rows={3}
        value={text}
        readOnly={isSending}
        aria-label={isReply ? say(['Reply', 'Antworten']) : say(['New comment', 'Neuer Kommentar'])}
        placeholder={isReply ? say(['Reply', 'Antworten']) : say(['Comment on the selection', 'Kommentar zur Auswahl'])}
        onChange={(event) => onChange(event.currentTarget.value)}
        onKeyDown={(event) => {
          if (event.key !== 'Enter' || !(event.ctrlKey || event.metaKey)) return
          event.preventDefault()
          event.stopPropagation()
          void send()
        }}
      />
      {isGone ? (
        <p role="status">
          {say(['What you commented on was deleted. Choose another place, your text stays.', 'Die kommentierte Stelle wurde gelöscht. Wähle eine andere, dein Text bleibt.'])}{' '}
          <button type="button" className="ac-button" onClick={onHere}>
            {say(['Use this place', 'Diese Stelle nehmen'])}
          </button>
        </p>
      ) : null}
      {error ? <p role="alert">{error}</p> : null}
      <footer>
        <button type="button" className="ac-button" onClick={leave}>
          {say(['Cancel', 'Abbrechen'])}
        </button>
        <button type="submit" className="ac-button ac-filled" disabled={!text.trim() || isSending || isGone}>
          {isReply ? say(['Reply', 'Antworten']) : say(['Comment', 'Kommentieren'])}
        </button>
      </footer>
    </Form>
  )
}
