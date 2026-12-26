import { Copy, FileOutput, FilePlus, FileInput, Replace, RotateCcw, RotateCw, Scissors, Trash2, X, type LucideIcon } from 'lucide-react'
import { useRef, useState, type DragEvent, type KeyboardEvent, type MouseEvent } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { IconButton } from '../ui/Button.tsx'
import { openPanel, useFrame, useHost, useMay, useSession } from './host.ts'
import { ranges } from './layout.ts'
import type { Picked } from './picked.ts'
import { Sources } from './panels/Sources.tsx'
import { Popup } from '../ui/Popup.tsx'
import { stemOf } from './panels/ExportPanel.tsx'
import { SwapDialog } from './SwapDialog.tsx'
import { SplitDialog } from './SplitDialog.tsx'
import { Thumb } from './Thumb.tsx'

function useChoosing(count: number) {
  const { frame } = useHost()
  const sheets = useFrame((held) => held.sheets)
  const last = useRef(0)
  const set = (pages: Iterable<number>) => frame.set({ sheets: new Set(pages) })
  const choose = (page: number, { shiftKey, ctrlKey, metaKey }: Pick<MouseEvent | KeyboardEvent, 'shiftKey' | 'ctrlKey' | 'metaKey'>) => {
    if (shiftKey) {
      const [from, to] = [Math.min(last.current, page), Math.max(last.current, page)]
      return set([...sheets, ...Array.from({ length: to - from + 1 }, (_, at) => from + at)])
    }
    last.current = page
    if (ctrlKey || metaKey) return set(sheets.has(page) ? [...sheets].filter((held) => held !== page) : [...sheets, page])
    set(sheets.size === 1 && sheets.has(page) ? [] : [page])
  }
  return { sheets, set, choose, all: () => set(Array.from({ length: count }, (_, at) => at)) }
}

function useMoves(sheets: ReadonlySet<number>, set: (pages: Iterable<number>) => void) {
  const { session, saving, file } = useHost()
  const pages = [...sheets].sort((a, b) => a - b)
  const move = async (to: number) => {
    const before = pages.filter((page) => page < to).length
    const acted = await session.act({ on: 'sheet', do: 'move', pages, to: to - before })
    if (acted?.changed) set(pages.map((_, at) => to - before + at))
  }
  const end = pages.length > 0 ? (pages.at(-1) ?? 0) + 1 : session.store.get().view.pages.length
  return {
    pages,
    move,
    turn: (by: number) => void session.act({ on: 'sheet', do: 'turn', pages, by }),
    remove: () => void session.act({ on: 'sheet', do: 'remove', pages }).then((acted) => acted?.changed && set([])),
    copy: () => void session.act({ on: 'sheet', do: 'copy', pages }),
    blank: () => {
      const model = session.store.get().view.pages[Math.max(0, end - 1)]
      void session.act({ on: 'sheet', do: 'blank', at: end, width: model?.width ?? 595, height: model?.height ?? 842 })
    },
    insert: async ([picked]: Picked[]) => {
      if (picked) await session.act({ on: 'sheet', do: 'insert', at: end, name: picked.name, pages: null }, picked.bytes)
    },
    take: async () => {
      const bytes = await session.export('pages', { pages })
      if (bytes) await saving.export([{ name: `${stemOf(file.name)} ${pages.length === 1 ? (pages[0] ?? 0) + 1 : `${(pages[0] ?? 0) + 1}-${(pages.at(-1) ?? 0) + 1}`}.pdf`, bytes }], session.refuse)
    },
  }
}

function Taking({ words, icon, off, onPicked }: { words: Words; icon: LucideIcon; off: boolean; onPicked: (picked: Picked[]) => void }) {
  const say = useWords()
  const anchor = useRef<HTMLDivElement>(null)
  const [open, setOpen] = useState(false)
  const close = () => setOpen(false)
  return (
    <div ref={anchor}>
      <IconButton icon={icon} words={words} shown off={off} onPress={() => setOpen(!open)} />
      {open ? (
        <Popup anchor={anchor} label={say(words)} onClose={close}>
          <Sources kind="any" role="menuitem" onPicked={(picked) => (close(), onPicked(picked))} />
        </Popup>
      ) : null}
    </div>
  )
}

export function Organise() {
  const host = useHost()
  const say = useWords()
  const sheets = useSession((state) => state.view.pages)
  const here = useFrame((frame) => frame.page)
  const may = useMay('arrange')
  const mayTake = useSession(({ view }) => view.state?.allows.extract ?? true)
  const choosing = useChoosing(sheets.length)
  const moves = useMoves(choosing.sheets, choosing.set)
  const [over, setOver] = useState<number | null>(null)
  const [words, setWords] = useState('')
  const [splitting, setSplitting] = useState(false)
  const [swapping, setSwapping] = useState<Picked | null>(null)
  const none = moves.pages.length === 0
  const drop = (event: DragEvent, to: number) => {
    event.preventDefault()
    setOver(null)
    void moves.move(to)
  }
  const key = (event: KeyboardEvent, page: number) => {
    if (event.key === ' ' || event.key === 'Enter') choosing.choose(page, event)
    else if (event.key === 'Delete' && may) moves.remove()
    else if (event.altKey && event.key === 'ArrowRight' && may) void moves.move(Math.min(sheets.length, (moves.pages.at(-1) ?? 0) + 2))
    else if (event.altKey && event.key === 'ArrowLeft' && may) void moves.move(Math.max(0, (moves.pages[0] ?? 0) - 1))
    else return
    event.preventDefault()
  }
  return (
    <section className="organise" aria-label={say(['Organise pages', 'Seiten verwalten'])}>
      <div className="tools" role="toolbar" aria-label={say(['Organise pages', 'Seiten verwalten'])}>
        <IconButton icon={RotateCcw} words={['Turn left', 'Links drehen']} off={none || !may} onPress={() => moves.turn(-90)} />
        <IconButton icon={RotateCw} words={['Turn right', 'Rechts drehen']} off={none || !may} onPress={() => moves.turn(90)} />
        <IconButton icon={Trash2} words={['Delete', 'Löschen']} keys="Delete" off={none || !may || moves.pages.length === sheets.length} onPress={moves.remove} />
        <IconButton icon={Copy} words={['Double', 'Verdoppeln']} off={none || !may} onPress={moves.copy} />
        <Taking words={['Insert file', 'Datei einfügen']} icon={FileInput} off={!may} onPicked={(picked) => void moves.insert(picked)} />
        <Taking words={['Replace', 'Ersetzen']} icon={Replace} off={none || !may} onPicked={([picked]) => setSwapping(picked ?? null)} />
        <IconButton icon={FilePlus} words={['Blank page', 'Leere Seite']} shown off={!may} onPress={moves.blank} />
        <IconButton icon={FileOutput} words={['Extract', 'Entnehmen']} shown off={none || !mayTake} onPress={() => void moves.take()} />
        <IconButton icon={Scissors} words={['Split', 'Aufteilen']} shown off={!mayTake || sheets.length < 2} onPress={() => setSplitting(true)} />
        <input
          className="which"
          aria-label={say(['Choose pages, for example 1-3, 8', 'Seiten wählen, zum Beispiel 1-3, 8'])}
          placeholder="1-3, 8"
          value={words}
          onChange={(event) => {
            setWords(event.currentTarget.value)
            const pages = ranges(event.currentTarget.value, sheets.length)
            if (pages) choosing.set(pages)
          }}
        />
        <button type="button" onClick={choosing.all}>
          {say(['All', 'Alle'])}
        </button>
        <output>{none ? '' : say([`${moves.pages.length} chosen`, `${moves.pages.length} gewählt`])}</output>
        <IconButton icon={X} words={['Close', 'Schließen']} className="end" onPress={() => openPanel(host, 'all')} />
      </div>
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
            <button type="button" autoFocus={page === here} aria-current={page === here ? 'page' : undefined} aria-pressed={choosing.sheets.has(page)} aria-label={say([`Page ${page + 1}`, `Seite ${page + 1}`])} onClick={(event) => choosing.choose(page, event)} onKeyDown={(event) => key(event, page)} onDoubleClick={() => (openPanel(host, null), setTimeout(() => host.go({ page }), 60))}>
              <Thumb page={page} width={150} />
              <span>{sheet.label && sheet.label !== String(page + 1) ? `${sheet.label} (${page + 1})` : page + 1}</span>
            </button>
          </li>
        ))}
      </ol>
      {swapping ? <SwapDialog picked={swapping} pages={moves.pages} onClose={() => setSwapping(null)} /> : null}
      {splitting ? <SplitDialog onClose={() => setSplitting(false)} /> : null}
    </section>
  )
}
