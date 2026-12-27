import { useEffect, useRef, type ReactNode } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { Form } from './Form.tsx'

type Props = { words: Words; onClose: () => void; onSubmit: () => void; submit?: Words; children: ReactNode; more?: ReactNode; error?: string | null }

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
        onSubmit={() => {
          onSubmit()
        }}
      >
        <header role="presentation">
          <h2>{say(words)}</h2>
        </header>
        <div className="entries">{children}</div>
        {error ? <p role="alert">{error}</p> : null}
        <footer role="presentation">
          {more ? <div className="aside">{more}</div> : null}
          <button type="button" className="ac-button" onClick={onClose}>
            {say(['Cancel', 'Abbrechen'])}
          </button>
          <button type="submit" className="ac-button ac-filled">
            {say(submit)}
          </button>
        </footer>
      </Form>
    </dialog>
  )
}
