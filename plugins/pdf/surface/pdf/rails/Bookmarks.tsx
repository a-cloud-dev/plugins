import { BookmarkPlus, ChevronRight, ListTree, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { useWords } from '../../core/words.ts'
import { IconButton } from '../../ui/Button.tsx'
import { useFrame, useHost, useMay, useSession } from '../host.ts'
import type { Bookmark } from '../model.ts'

function Entry({ item, path, naming, onName }: { item: Bookmark; path: number[]; naming: string | null; onName: (path: string | null) => void }) {
  const host = useHost()
  const say = useWords()
  const may = useMay('change')
  const [open, setOpen] = useState(item.open)
  const key = path.join('.')
  const rename = (title: string) => {
    onName(null)
    if (title.trim() && title !== item.title) void host.session.act({ on: 'file', do: 'nameBookmark', path, title: title.trim() })
  }
  return (
    <li>
      <div className="mark-line">
        <button type="button" className={`fold ${open ? 'open' : ''}`} aria-label={open ? say(['Fold', 'Zuklappen']) : say(['Unfold', 'Aufklappen'])} aria-expanded={open} hidden={item.children.length === 0} onClick={() => setOpen(!open)}>
          <ChevronRight size={14} aria-hidden />
        </button>
        {naming === key ? (
          <input autoFocus defaultValue={item.title} aria-label={say(['Name of the bookmark', 'Name des Lesezeichens'])} onBlur={(event) => rename(event.currentTarget.value)} onKeyDown={(event) => (event.stopPropagation(), event.key === 'Enter' && event.currentTarget.blur())} />
        ) : (
          <button type="button" className="to" style={{ fontWeight: item.bold ? 600 : undefined, fontStyle: item.italic ? 'italic' : undefined }} onClick={() => host.follow(item.to)} onDoubleClick={() => may && onName(key)}>
            {item.title}
          </button>
        )}
        {may ? <IconButton icon={Trash2} words={['Remove bookmark', 'Lesezeichen entfernen']} className="late" onPress={() => void host.session.act({ on: 'file', do: 'removeBookmark', path })} /> : null}
      </div>
      {open && item.children.length > 0 ? (
        <ul>
          {item.children.map((child, at) => (
            <Entry key={at} item={child} path={[...path, at]} naming={naming} onName={onName} />
          ))}
        </ul>
      ) : null}
    </li>
  )
}

export function Bookmarks() {
  const host = useHost()
  const say = useWords()
  const may = useMay('change')
  const page = useFrame((frame) => frame.page)
  const items = useSession((state) => state.view.bookmarks)
  const [naming, setNaming] = useState<string | null>(null)
  const add = async () => {
    const title = host.session.store.get().chosen?.text.split('\n')[0]?.slice(0, 120) || say([`Page ${page + 1}`, `Seite ${page + 1}`])
    const acted = await host.session.act({ on: 'file', do: 'addBookmark', index: items.length, title, page })
    if (acted?.changed) setNaming(String(items.length))
  }
  return (
    <>
      {may ? (
        <div className="tools">
          <IconButton icon={BookmarkPlus} words={['New bookmark here', 'Neues Lesezeichen hier']} shown onPress={() => void add()} />
          <IconButton icon={ListTree} words={['From headings', 'Aus Überschriften']} shown onPress={() => void host.session.act({ on: 'file', do: 'bookmarksFromHeadings' })} />
        </div>
      ) : null}
      {items.length === 0 ? <p className="empty">{say(['This file has no bookmarks.', 'Diese Datei hat keine Lesezeichen.'])}</p> : null}
      <ul className="tree">
        {items.map((item, at) => (
          <Entry key={at} item={item} path={[at]} naming={naming} onName={setNaming} />
        ))}
      </ul>
    </>
  )
}
