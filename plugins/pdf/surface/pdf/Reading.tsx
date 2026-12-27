import { BookOpen, Check, ChevronLeft, ChevronRight, X } from 'lucide-react'
import { APPLE, useWords, type Words } from '../core/words.ts'
import { IconButton } from '../ui/Button.tsx'
import { readIn, turnTo, useFrame, useHost, useSession } from './host.ts'
import type { Side } from './layout.ts'

const SIDES: readonly { side: Side; words: Words }[] = [
  { side: 'one', words: ['One page', 'Eine Seite'] },
  { side: 'two', words: ['Two pages', 'Zwei Seiten'] },
  { side: 'cover', words: ['Two pages, first one alone', 'Zwei Seiten, erste allein'] },
]

export function DisplayItems({ onDone }: { onDone: () => void }) {
  const host = useHost()
  const say = useWords()
  const { side, reading, fit } = useFrame((frame) => frame)
  const take = (next: Side) => {
    host.frame.set({ side: next, fit: fit ?? 'width' })
    onDone()
  }
  const read = () => {
    onDone()
    readIn(host, !reading)
  }
  return (
    <>
      {SIDES.map((entry) => (
        <button key={entry.side} type="button" role="menuitemradio" aria-checked={side === entry.side} onClick={() => take(entry.side)}>
          <Check size={16} aria-hidden style={{ opacity: side === entry.side ? 1 : 0 }} />
          {say(entry.words)}
        </button>
      ))}
      <button type="button" role="menuitem" onClick={read}>
        <BookOpen size={16} aria-hidden />
        <span>{reading ? say(['Leave the reading view', 'Leseansicht verlassen']) : say(['Reading view', 'Leseansicht'])}</span>
        {APPLE ? null : <kbd>{say(['Ctrl+H', 'Strg+H'])}</kbd>}
      </button>
    </>
  )
}

export function ReadingBar() {
  const host = useHost()
  const say = useWords()
  const { reading, page } = useFrame((frame) => frame)
  const pages = useSession((state) => state.view.pages.length)
  if (!reading) return null
  return (
    <div className="reading-bar" role="toolbar" aria-label={say(['Reading view', 'Leseansicht'])}>
      <IconButton icon={ChevronLeft} words={['Previous page', 'Vorige Seite']} off={page === 0} onPress={() => turnTo(host, -1)} />
      <span aria-live="polite">{say([`${page + 1} of ${pages}`, `${page + 1} von ${pages}`])}</span>
      <IconButton icon={ChevronRight} words={['Next page', 'Nächste Seite']} off={page >= pages - 1} onPress={() => turnTo(host, 1)} />
      <IconButton icon={X} words={['Leave the reading view', 'Leseansicht verlassen']} keys="Escape" onPress={() => readIn(host, false)} />
    </div>
  )
}
