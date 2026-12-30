import { useEffect, useRef, useState } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { found } from '../tools/search.ts'
import type { Session } from '../tools/session.ts'
import { SignButton } from './Button.tsx'

export function Search({ session, onClose }: { session: Session; onClose: () => void }) {
  const say = useWords()
  const { editor, board, stage } = session
  const field = useRef<HTMLInputElement>(null)
  const [words, setWords] = useState('')
  const [at, setAt] = useState(0)
  useStore(editor.store, (state) => state.turn)
  const hits = found(board.all(), words)
  const go = (to: number, list = hits): void => {
    const nth = list.length === 0 ? 0 : (to + list.length) % list.length
    setAt(nth)
    const thing = list[nth]
    if (!thing) return editor.choose([])
    editor.choose([thing.id])
    if (stage.view.zoom < 0.5) editor.show([thing])
    else editor.reveal([thing])
  }
  useEffect(() => field.current?.focus(), [])
  return (
    <div
      className="tray search"
      role="search"
      onKeyDown={(event) => {
        event.stopPropagation()
        if (event.key === 'Escape') onClose()
        if (event.key === 'Enter' && event.target === field.current) go(at + (event.shiftKey ? -1 : 1))
      }}
    >
      <input
        ref={field}
        className="ac-field"
        type="search"
        maxLength={200}
        value={words}
        aria-label={say(['Search on this board', 'Auf diesem Board suchen'])}
        placeholder={say(['Search on this board', 'Auf diesem Board suchen'])}
        onChange={({ target }) => {
          setWords(target.value)
          go(0, found(board.all(), target.value))
        }}
      />
      <span role="status">{words.trim() === '' ? '' : hits.length === 0 ? say(['Nothing', 'Nichts']) : `${Math.min(at, hits.length - 1) + 1}/${hits.length}`}</span>
      <SignButton words={['Previous', 'Vorheriges']} sign="arrow-up" disabled={hits.length === 0} onPress={() => go(at - 1)} />
      <SignButton words={['Next', 'Nächstes']} sign="arrow-down" disabled={hits.length === 0} onPress={() => go(at + 1)} />
      <SignButton words={['Close', 'Schließen']} sign="close" onPress={onClose} />
    </div>
  )
}
