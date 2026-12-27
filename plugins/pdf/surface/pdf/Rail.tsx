import type { SurfaceEntry } from '@a-cloud/ui/surface'
import { Bookmark, Images, MessagesSquare, Paperclip, X, type LucideIcon } from 'lucide-react'
import { useWords, type Words } from '../core/words.ts'
import { IconButton } from '../ui/Button.tsx'
import { mayNow, openRail, useFrame, useHost, useSession, type Host, type Rail as Kind } from './host.ts'
import { Attachments } from './rails/Attachments.tsx'
import { Bookmarks } from './rails/Bookmarks.tsx'
import { Comments } from './rails/Comments.tsx'
import { Thumbs } from './rails/Thumbs.tsx'

type IconName = NonNullable<SurfaceEntry['icon']>

const KINDS: readonly { kind: Exclude<Kind, null>; words: Words; icon: LucideIcon; sign: IconName }[] = [
  { kind: 'comments', words: ['Comments', 'Kommentare'], icon: MessagesSquare, sign: 'comment' },
  { kind: 'bookmarks', words: ['Bookmarks', 'Lesezeichen'], icon: Bookmark, sign: 'bookmark' },
  { kind: 'pages', words: ['Pages', 'Seiten'], icon: Images, sign: 'page' },
  { kind: 'attachments', words: ['Attached files', 'Angehängte Dateien'], icon: Paperclip, sign: 'paperclip' },
]

const SHOWN = { comments: Comments, bookmarks: Bookmarks, pages: Thumbs, attachments: Attachments }

export function railsOf(host: Host) {
  const { view } = host.session.store.get()
  return KINDS.filter(({ kind }) => kind !== 'attachments' || view.attachments.length > 0 || mayNow(host, 'change') || host.frame.get().rail === kind)
}

export function RailButtons() {
  const host = useHost()
  const say = useWords()
  const rail = useFrame((frame) => frame.rail)
  useSession((state) => state.view)
  return (
    <div className="rail" role="toolbar" aria-orientation="vertical" aria-label={say(['Panels', 'Bereiche'])}>
      {railsOf(host).map(({ kind, words, icon }) => (
        <IconButton key={kind} icon={icon} words={words} pressed={rail === kind} onPress={() => openRail(host, rail === kind ? null : kind)} />
      ))}
    </div>
  )
}

export function RailPanel() {
  const host = useHost()
  const say = useWords()
  const rail = useFrame((frame) => frame.rail)
  if (!rail) return null
  const Shown = SHOWN[rail]
  const words = KINDS.find(({ kind }) => kind === rail)?.words ?? ['', '']
  return (
    <aside className="side right" aria-label={say(words)}>
      <header>
        <h2>{say(words)}</h2>
        <IconButton icon={X} words={['Close', 'Schließen']} onPress={() => openRail(host, null)} />
      </header>
      <Shown />
    </aside>
  )
}
