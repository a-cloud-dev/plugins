import { Bookmark, Images, LayoutGrid, MessagesSquare, Paperclip, X, type LucideIcon } from 'lucide-react'
import { useWords, type Words } from '../core/words.ts'
import { IconButton } from '../ui/Button.tsx'
import { openPanel, openRail, useFrame, useHost, useMay, useSession, type Rail as Kind } from './host.ts'
import { Attachments } from './rails/Attachments.tsx'
import { Bookmarks } from './rails/Bookmarks.tsx'
import { Comments } from './rails/Comments.tsx'
import { Thumbs } from './rails/Thumbs.tsx'

const KINDS: readonly { kind: Exclude<Kind, null>; words: Words; icon: LucideIcon }[] = [
  { kind: 'comments', words: ['Comments', 'Kommentare'], icon: MessagesSquare },
  { kind: 'bookmarks', words: ['Bookmarks', 'Lesezeichen'], icon: Bookmark },
  { kind: 'pages', words: ['Pages', 'Seiten'], icon: Images },
  { kind: 'attachments', words: ['Attached files', 'Angehängte Dateien'], icon: Paperclip },
]

const SHOWN = { comments: Comments, bookmarks: Bookmarks, pages: Thumbs, attachments: Attachments }

export function RailButtons() {
  const host = useHost()
  const say = useWords()
  const rail = useFrame((frame) => frame.rail)
  const attached = useSession((state) => state.view.attachments.length)
  const may = useMay('change')
  const panel = useFrame((frame) => frame.panel)
  return (
    <div className="rail" role="toolbar" aria-orientation="vertical" aria-label={say(['Panels', 'Bereiche'])}>
      <IconButton className="every" icon={LayoutGrid} words={['All tools', 'Alle Werkzeuge']} pressed={panel !== null} onPress={() => openPanel(host, panel ? null : 'all')} />
      {KINDS.filter(({ kind }) => kind !== 'attachments' || attached > 0 || may || rail === kind).map(({ kind, words, icon }) => (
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
