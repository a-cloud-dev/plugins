import { SlidersHorizontal, X } from 'lucide-react'
import { useRef, useState, type DragEvent, type KeyboardEvent } from 'react'
import { useWords } from '../core/words.ts'
import { IconButton } from '../ui/Button.tsx'
import { arranging, chosenPages } from './arranging.ts'
import { openPanel, useFrame, useHost, useMay, useSession } from './host.ts'
import { ORGANISE, PagesPanel, useForPages } from './panels/PagesPanel.tsx'
import { Thumb } from './Thumb.tsx'

type Press = { shiftKey: boolean; ctrlKey: boolean; metaKey: boolean; pointerType?: string }

export const isAdding = ({ ctrlKey, metaKey, pointerType }: Omit<Press, 'shiftKey'>): boolean => ctrlKey || metaKey || pointerType === 'touch'

function useChoosing() {
  const { frame } = useHost()
  const sheets = useFrame((held) => held.sheets)
  const last = useRef(0)
  const set = (pages: Iterable<number>) => frame.set({ sheets: new Set(pages) })
  const choose = (page: number, press: Press) => {
    if (press.shiftKey) {
      const [from, to] = [Math.min(last.current, page), Math.max(last.current, page)]
      return set([...sheets, ...Array.from({ length: to - from + 1 }, (_, at) => from + at)])
    }
    last.current = page
    if (isAdding(press)) return set(sheets.has(page) ? [...sheets].filter((held) => held !== page) : [...sheets, page])
    set(sheets.size === 1 && sheets.has(page) ? [] : [page])
  }
  return { sheets, set, choose }
}

function PagesFoot({ onMore, isOpen }: { onMore: () => void; isOpen: boolean }) {
  const host = useHost()
  const say = useWords()
  const { left, right, copy, remove } = useForPages()
  return (
    <div className="foot" role="toolbar" aria-label={say(ORGANISE)}>
      <IconButton icon={X} words={['Close', 'Schließen']} onPress={() => openPanel(host, null)} />
      {[left, right, copy, remove].map(({ words, icon, off, run }) => (
        <IconButton key={words[0]} icon={icon} words={words} off={off} onPress={() => void run()} />
      ))}
      <IconButton icon={SlidersHorizontal} words={['More for the pages', 'Mehr für die Seiten']} pressed={isOpen} onPress={onMore} />
    </div>
  )
}

function Grid() {
  const host = useHost()
  const say = useWords()
  const sheets = useSession((state) => state.view.pages)
  const here = useFrame((frame) => frame.page)
  const may = useMay('arrange')
  const choosing = useChoosing()
  const [over, setOver] = useState<number | null>(null)
  const move = (to: number) => void arranging(host).move(Math.max(0, Math.min(sheets.length, to)))
  const drop = (event: DragEvent, to: number) => {
    event.preventDefault()
    setOver(null)
    move(to)
  }
  const key = (event: KeyboardEvent, page: number) => {
    const pages = chosenPages(host)
    if (event.key === ' ' || event.key === 'Enter') choosing.choose(page, event)
    else if (event.key === 'Delete' && may && pages.length < sheets.length) arranging(host).remove()
    else if (event.altKey && event.key === 'ArrowRight' && may) move((pages.at(-1) ?? 0) + 2)
    else if (event.altKey && event.key === 'ArrowLeft' && may) move((pages[0] ?? 0) - 1)
    else return
    event.preventDefault()
  }
  return (
    <section className="organise" aria-label={say(ORGANISE)}>
      <ol className="grid" onDragLeave={() => setOver(null)}>
        {sheets.map((sheet, page) => (
          <li
            key={page}
            className={over === page ? 'before' : over === page + 1 && page === sheets.length - 1 ? 'after' : ''}
            draggable={may}
            onDragStart={(event) => {
              event.dataTransfer.effectAllowed = 'move'
              event.dataTransfer.setData('text/plain', String(page))
              if (!choosing.sheets.has(page)) choosing.set([page])
            }}
            onDragOver={(event) => {
              event.preventDefault()
              const box = event.currentTarget.getBoundingClientRect()
              setOver(event.clientX > box.left + box.width / 2 ? page + 1 : page)
            }}
            onDrop={(event) => drop(event, over ?? page)}
          >
            <button type="button" autoFocus={page === here} aria-current={page === here ? 'page' : undefined} aria-pressed={choosing.sheets.has(page)} aria-label={say([`Page ${page + 1}`, `Seite ${page + 1}`])} onClick={(event) => choosing.choose(page, event.nativeEvent)} onKeyDown={(event) => key(event, page)} onDoubleClick={() => (openPanel(host, null), setTimeout(() => host.go({ page }), 60))}>
              <Thumb page={page} width={150} />
              <span>{sheet.label && sheet.label !== String(page + 1) ? `${sheet.label} (${page + 1})` : page + 1}</span>
            </button>
          </li>
        ))}
      </ol>
    </section>
  )
}

export function Organise({ isNarrow }: { isNarrow: boolean }) {
  const [open, setOpen] = useState(false)
  if (!isNarrow) {
    return (
      <>
        <PagesPanel />
        <Grid />
      </>
    )
  }
  return (
    <>
      <Grid />
      {open ? <PagesPanel onClose={() => setOpen(false)} /> : null}
      <PagesFoot isOpen={open} onMore={() => setOpen(!open)} />
    </>
  )
}
