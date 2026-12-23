import { X } from 'lucide-react'
import type { ReactNode } from 'react'
import { useWords, type Words } from '../core/words.ts'

export function Pane({ words, left, onClose, children }: { words: Words; left?: boolean; onClose: () => void; children: ReactNode }) {
  const say = useWords()
  return (
    <aside className={left ? 'pane left' : 'pane'} aria-label={say(words)} onKeyDown={(event) => event.key === 'Escape' && onClose()}>
      <header>
        <h2>{say(words)}</h2>
        <button type="button" className="control small" aria-label={say(['Close', 'Schließen'])} onClick={onClose}>
          <X size={16} aria-hidden />
        </button>
      </header>
      {children}
    </aside>
  )
}
