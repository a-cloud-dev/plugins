import { X } from 'lucide-react'
import { use, useEffect, useRef, type ReactNode } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { HostContext } from './Control.tsx'

export function Pane({ words, left, onClose, children }: { words: Words; left?: boolean; onClose: () => void; children: ReactNode }) {
  const say = useWords()
  const back = use(HostContext)?.back
  useEffect(() => () => void setTimeout(() => document.activeElement === document.body && back?.()), [back])
  const pane = useRef<HTMLElement>(null)
  useEffect(() => {
    const finish = ({ target }: PointerEvent) => {
      const field = document.activeElement
      if (field instanceof HTMLElement && pane.current?.contains(field) && !pane.current.contains(target as Node)) field.blur()
    }
    document.addEventListener('pointerdown', finish, true)
    return () => document.removeEventListener('pointerdown', finish, true)
  }, [])
  return (
    <aside ref={pane} className={left ? 'pane left' : 'pane'} aria-label={say(words)} onKeyDown={(event) => event.key === 'Escape' && onClose()}>
      <header>
        <h2>{say(words)}</h2>
        <button type="button" className="ac-icon-button" aria-label={say(['Close', 'Schließen'])} onClick={onClose}>
          <X size={16} aria-hidden />
        </button>
      </header>
      {children}
    </aside>
  )
}
