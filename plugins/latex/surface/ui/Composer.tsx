import { useState, type KeyboardEvent } from 'react'
import { useWords, type Words } from '../core/words.ts'

type Props = { label: Words; body?: string; put?: string; isFirst?: boolean; onSend: (body: string, put: string) => Promise<boolean>; onDrop?: () => void }

export function Composer({ label, body: given = '', put: old, isFirst = false, onSend, onDrop }: Props) {
  const say = useWords()
  const [body, setBody] = useState(given)
  const [put, setPut] = useState(old ?? '')
  const [isBusy, setBusy] = useState(false)
  const isEmpty = old === undefined ? body.trim() === '' : put === old
  const send = async () => {
    if (isEmpty || isBusy) return
    setBusy(true)
    if ((await onSend(body, put)) && !onDrop) setBody('')
    setBusy(false)
  }
  const press = (event: KeyboardEvent) => {
    if (event.key === 'Escape' && onDrop) onDrop()
    if (event.key !== 'Enter' || !(event.ctrlKey || event.metaKey)) return
    event.preventDefault()
    event.stopPropagation()
    void send()
  }
  const about = say(old === undefined ? label : ['Reason, if you like', 'Grund, wenn du magst'])
  return (
    <div className="composer" onKeyDown={press}>
      {old === undefined ? null : <textarea className="ac-field put" rows={3} value={put} autoFocus={isFirst} aria-label={say(['New text', 'Neuer Text'])} onChange={({ target }) => setPut(target.value)} />}
      <textarea className="ac-field" rows={2} value={body} autoFocus={isFirst && old === undefined} placeholder={about} aria-label={about} onChange={({ target }) => setBody(target.value)} />
      <div className="deciding">
        <button type="button" className="ac-button" disabled={isEmpty || isBusy} onClick={() => void send()}>{say(label)}</button>
        {onDrop ? <button type="button" className="ac-button" onClick={onDrop}>{say(['Cancel', 'Abbrechen'])}</button> : null}
      </div>
    </div>
  )
}
