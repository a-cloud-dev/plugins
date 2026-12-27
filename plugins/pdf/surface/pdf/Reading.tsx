import { ChevronLeft, ChevronRight, X } from 'lucide-react'
import type { Choice } from '../core/menu.ts'
import { useWords, type Words } from '../core/words.ts'
import { IconButton } from '../ui/Button.tsx'
import { readIn, turnTo, useFrame, useHost, useSession, type Host } from './host.ts'
import type { Side } from './layout.ts'

const SIDES: readonly { side: Side; words: Words }[] = [
  { side: 'one', words: ['One page', 'Eine Seite'] },
  { side: 'two', words: ['Two pages', 'Zwei Seiten'] },
  { side: 'cover', words: ['Two pages, first one alone', 'Zwei Seiten, erste allein'] },
]

export function sidesOf({ frame }: Host): Choice[] {
  const { side, fit } = frame.get()
  return SIDES.map((entry) => ({ words: entry.words, checked: side === entry.side, run: () => frame.set({ side: entry.side, fit: fit ?? 'width' }) }))
}

export function reading(host: Host): Choice {
  const isReading = host.frame.get().reading
  return { icon: 'read', words: isReading ? ['Leave the reading view', 'Leseansicht verlassen'] : ['Reading view', 'Leseansicht'], run: () => readIn(host, !isReading) }
}

export function ReadingBar() {
  const host = useHost()
  const say = useWords()
  const { reading: isReading, page } = useFrame((frame) => frame)
  const pages = useSession((state) => state.view.pages.length)
  if (!isReading) return null
  return (
    <div className="reading-bar" role="toolbar" aria-label={say(['Reading view', 'Leseansicht'])}>
      <IconButton icon={ChevronLeft} words={['Previous page', 'Vorige Seite']} off={page === 0} onPress={() => turnTo(host, -1)} />
      <span aria-live="polite">{say([`${page + 1} of ${pages}`, `${page + 1} von ${pages}`])}</span>
      <IconButton icon={ChevronRight} words={['Next page', 'Nächste Seite']} off={page >= pages - 1} onPress={() => turnTo(host, 1)} />
      <IconButton icon={X} words={['Leave the reading view', 'Leseansicht verlassen']} keys="Escape" onPress={() => readIn(host, false)} />
    </div>
  )
}
