import { ArrowLeft, X } from 'lucide-react'
import type { ReactNode } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { IconButton } from '../../ui/Button.tsx'
import { openPanel, useHost } from '../host.ts'

export function PanelFrame({ words, back = true, onClose, children }: { words: Words; back?: boolean; onClose?: () => void; children: ReactNode }) {
  const host = useHost()
  const say = useWords()
  return (
    <aside className="side left" aria-label={say(words)}>
      <header>
        {back ? <IconButton icon={ArrowLeft} words={['All tools', 'Alle Werkzeuge']} onPress={() => openPanel(host, 'all')} /> : null}
        <h2>{say(words)}</h2>
        <IconButton icon={X} words={['Close', 'Schließen']} onPress={onClose ?? (() => openPanel(host, null))} />
      </header>
      {children}
    </aside>
  )
}
