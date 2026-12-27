import { BookmarkPlus, Copy, FileText, Highlighter, Link2, MessageSquare, MessageSquarePlus, Printer, RotateCw, Search, Strikethrough, Trash2, Type, Underline, type LucideIcon } from 'lucide-react'
import { useRef, useState, type MouseEvent, type ReactNode } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { Popup } from '../ui/Popup.tsx'
import { spotOf } from './gesture.ts'
import { openRail, takeTool, useFrame, useHost, useMay, useSession, type Host } from './host.ts'
import { removeComment } from './layers/Annotations.tsx'
import { markChosen, noteOnChosen } from './layers/Marks.tsx'
import type { Box, Comment, Link, Spot } from './model.ts'
import { place } from './strokes.ts'

type At = { x: number; y: number; spot: Spot | null }
type Entry = { icon: LucideIcon; words: Words; run: () => unknown; keys?: string }

const UNSEEN = new Set(['Popup', 'Link', 'Widget'])
const LONGEST = 24

const within = ([left, top, width, height]: Box, { x, y }: Spot): boolean => x >= left && x <= left + width && y >= top && y <= top + height

export function under(spot: Spot | null, comments: readonly Comment[], links: readonly Link[]): { comment: Comment | undefined; link: Link | undefined } {
  if (!spot) return { comment: undefined, link: undefined }
  const size = ({ box }: Comment) => box[2] * box[3]
  const comment = comments.filter((held) => held.page === spot.page && !held.answers && !UNSEEN.has(held.kind) && within(held.box, spot)).sort((a, b) => size(a) - size(b))[0]
  return { comment, link: links.find((held) => held.page === spot.page && held.boxes.some((box) => within(box, spot))) }
}

export function useContextMenu() {
  const host = useHost()
  const [at, setAt] = useState<At | null>(null)
  const open = (event: MouseEvent<HTMLDivElement>) => {
    const native = event.nativeEvent as PointerEvent
    if (native.pointerType === 'touch' || (event.target as Element).closest('input, textarea, select, .popup')) return
    event.preventDefault()
    const spot = spotOf(event.currentTarget, event, host)
    setAt({ x: event.clientX, y: event.clientY, spot })
  }
  return { at, open, close: () => setAt(null) }
}

function copied(text: string): void {
  const give = (event: ClipboardEvent) => {
    event.preventDefault()
    event.stopImmediatePropagation()
    event.clipboardData?.setData('text/plain', text)
  }
  addEventListener('copy', give, { capture: true, once: true })
  document.execCommand('copy')
  removeEventListener('copy', give, { capture: true })
}

function useTextEntries(host: Host): Entry[] {
  const chosen = useSession((state) => state.chosen)
  const copy = useSession(({ view }) => view.state?.allows.copy ?? true)
  const may = useMay('comment')
  if (!chosen) return []
  const words = chosen.text.replace(/\s+/g, ' ').trim()
  const short = words.length > LONGEST ? `${words.slice(0, LONGEST)}…` : words
  const seek = () => {
    const { search } = host.frame.get()
    host.frame.set({ search: { ...search, open: true, words } })
  }
  return [
    ...(copy ? [{ icon: Copy, words: ['Copy', 'Kopieren'] as Words, run: () => copied(chosen.text) }] : []),
    ...(may
      ? [
          { icon: Highlighter, words: ['Highlight', 'Hervorheben'] as Words, run: () => markChosen(host, 'highlight') },
          { icon: Underline, words: ['Underline', 'Unterstreichen'] as Words, run: () => markChosen(host, 'underline') },
          { icon: Strikethrough, words: ['Strike through', 'Durchstreichen'] as Words, run: () => markChosen(host, 'strike') },
          { icon: MessageSquarePlus, words: ['Comment', 'Kommentieren'] as Words, run: () => noteOnChosen(host) },
        ]
      : []),
    { icon: Search, words: [`Search for “${short}”`, `„${short}“ suchen`], run: seek },
  ]
}

function useThingEntries(host: Host, spot: Spot | null): Entry[] {
  const { comments, links } = useSession((state) => state.view)
  const may = useMay('comment')
  const { comment, link } = under(spot, comments, links)
  const url = link && 'url' in link.to ? link.to.url : null
  const write = () => {
    if (!comment) return
    host.frame.set({ comment: { page: comment.page, index: comment.index }, writing: 'text' })
    openRail(host, 'comments')
  }
  return [
    ...(url === null ? [] : [{ icon: Link2, words: ['Copy the address', 'Adresse kopieren'] as Words, run: () => copied(url) }]),
    ...(comment && may
      ? [
          { icon: MessageSquare, words: ['Write a comment', 'Kommentar schreiben'] as Words, run: write },
          { icon: Trash2, words: ['Delete', 'Löschen'] as Words, run: () => removeComment(host, comment) },
        ]
      : []),
  ]
}

function usePageEntries(host: Host, spot: Spot | null): Entry[] {
  const say = useWords()
  const [comment, arrange, change] = [useMay('comment'), useMay('arrange'), useMay('change')]
  const print = useSession(({ view }) => view.state?.allows.print ?? true)
  const bookmarks = useSession((state) => state.view.bookmarks.length)
  const here = spot?.page ?? host.frame.get().page
  const mark = async () => {
    const title = say([`Page ${here + 1}`, `Seite ${here + 1}`])
    if ((await host.session.act({ on: 'file', do: 'addBookmark', index: bookmarks, title, page: here }))?.changed) openRail(host, 'bookmarks')
  }
  const put = (tool: 'note' | 'text') => () => {
    if (!spot) return
    takeTool(host, tool)
    return place(host, tool, spot)
  }
  return [
    ...(spot && comment
      ? [
          { icon: MessageSquarePlus, words: ['Comment here', 'Hier kommentieren'] as Words, run: put('note') },
          { icon: Type, words: ['Text here', 'Text hier einfügen'] as Words, run: put('text') },
        ]
      : []),
    ...(change ? [{ icon: BookmarkPlus, words: ['Bookmark this page', 'Lesezeichen für diese Seite'] as Words, run: mark }] : []),
    ...(arrange ? [{ icon: RotateCw, words: ['Turn this page', 'Diese Seite drehen'] as Words, run: () => host.session.act({ on: 'sheet', do: 'turn', pages: [here], by: 90 }) }] : []),
    ...(print ? [{ icon: Printer, words: ['Print', 'Drucken'] as Words, run: host.print }] : []),
    { icon: FileText, words: ['Properties', 'Eigenschaften'], run: () => host.frame.set({ dialog: 'about' }) },
  ]
}

export function ContextMenu({ at, onClose }: { at: At; onClose: () => void }) {
  const host = useHost()
  const say = useWords()
  const anchor = useRef<HTMLSpanElement>(null)
  const reading = useFrame((frame) => frame.reading)
  const text = useTextEntries(host)
  const thing = useThingEntries(host, at.spot)
  const page = usePageEntries(host, at.spot)
  const shown = text.length > 0 ? [text] : reading ? [thing, page.slice(-2)] : [thing, page]
  const close = () => {
    onClose()
    document.querySelector<HTMLElement>('.pages')?.focus({ preventScroll: true })
  }
  const line = ({ icon: Icon, words, run }: Entry): ReactNode => (
    <button
      key={words[0]}
      type="button"
      role="menuitem"
      onClick={() => {
        close()
        void run()
      }}
    >
      <Icon size={16} aria-hidden />
      {say(words)}
    </button>
  )
  return (
    <>
      <span ref={anchor} aria-hidden style={{ position: 'fixed', left: at.x, top: at.y }} />
      <Popup anchor={anchor} label={say(['What to do here', 'Was hier möglich ist'])} onClose={close}>
        {shown.map((entries, part) => (
          <div key={part} role="group">
            {entries.map(line)}
          </div>
        ))}
      </Popup>
    </>
  )
}
