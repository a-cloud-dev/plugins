import { X } from 'lucide-react'
import { useEffect, useRef, type ReactNode } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { Form } from './Form.tsx'

type Props = { words: Words; onClose: () => void; onSubmit?: () => void; submit?: Words; children: ReactNode; more?: ReactNode; error?: string | null }

export function Dialog({ words, onClose, onSubmit, submit = ['OK', 'OK'], children, more, error }: Props) {
  const say = useWords()
  const box = useRef<HTMLDialogElement>(null)
  useEffect(() => {
    const before = document.activeElement as HTMLElement | null
    box.current?.showModal()
    box.current?.querySelector<HTMLElement>('input, select, textarea')?.focus()
    return () => before?.focus({ preventScroll: true })
  }, [])
  return (
    <dialog
      ref={box}
      className="dialog"
      aria-label={say(words)}
      onCancel={(event) => {
        event.preventDefault()
        onClose()
      }}
      onKeyDown={(event) => event.stopPropagation()}
    >
      <Form
        onSend={() => {
          ;(onSubmit ?? onClose)()
        }}
      >
        <header>
          <h2>{say(words)}</h2>
          <button type="button" className="ac-icon-button" aria-label={say(['Close', 'Schließen'])} onClick={onClose}>
            <X size={16} aria-hidden />
          </button>
        </header>
        <div className="fields">{children}</div>
        {error ? <p role="alert">{error}</p> : null}
        <footer>
          {more}
          {onSubmit ? (
            <button type="button" className="ac-button" onClick={onClose}>
              {say(['Cancel', 'Abbrechen'])}
            </button>
          ) : null}
          <button type="submit" className="ac-button ac-filled">
            {say(onSubmit ? submit : ['Close', 'Schließen'])}
          </button>
        </footer>
      </Form>
    </dialog>
  )
}
