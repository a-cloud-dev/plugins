import { Copy, FileOutput, FilePlus, RotateCcw, RotateCw, Scissors, Trash2, type LucideIcon } from 'lucide-react'
import { useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { arranging, chosenPages } from '../arranging.ts'
import { useFrame, useHost, useMay, useSession } from '../host.ts'
import { ranges } from '../layout.ts'
import type { Picked } from '../picked.ts'
import { SplitDialog } from '../SplitDialog.tsx'
import { SwapDialog } from '../SwapDialog.tsx'
import { PanelFrame } from './Panel.tsx'
import { Sources } from './Sources.tsx'

type Entry = { words: Words; icon: LucideIcon; off: boolean; run: () => unknown }

export const ORGANISE: Words = ['Organise pages', 'Seiten verwalten']

export function useForPages(): Record<'left' | 'right' | 'copy' | 'remove' | 'take', Entry> {
  const host = useHost()
  const may = useMay('arrange')
  const mayTake = useSession(({ view }) => view.state?.allows.extract ?? true)
  const count = useSession(({ view }) => view.pages.length)
  const none = useFrame(({ sheets }) => sheets.size === 0)
  const all = useFrame(({ sheets }) => sheets.size === count)
  const now = () => arranging(host)
  return {
    left: { words: ['Rotate left', 'Links drehen'], icon: RotateCcw, off: none || !may, run: () => now().turn(-90) },
    right: { words: ['Rotate right', 'Rechts drehen'], icon: RotateCw, off: none || !may, run: () => now().turn(90) },
    copy: { words: ['Duplicate', 'Duplizieren'], icon: Copy, off: none || !may, run: () => now().copy() },
    remove: { words: ['Delete', 'Löschen'], icon: Trash2, off: none || all || !may, run: () => now().remove() },
    take: { words: ['Extract', 'Entnehmen'], icon: FileOutput, off: none || !mayTake, run: () => now().take() },
  }
}

function Line({ words, icon: Icon, off, run }: Entry) {
  const say = useWords()
  return (
    <button type="button" disabled={off} onClick={() => void run()}>
      <Icon size={18} strokeWidth={1.75} aria-hidden />
      {say(words)}
    </button>
  )
}

function Which() {
  const host = useHost()
  const say = useWords()
  const count = useSession(({ view }) => view.pages.length)
  const chosen = useFrame(({ sheets }) => sheets.size)
  const [words, setWords] = useState('')
  const choose = (pages: Iterable<number>) => host.frame.set({ sheets: new Set(pages) })
  const write = (text: string) => {
    setWords(text)
    const pages = ranges(text, count)
    if (pages) choose(pages)
  }
  return (
    <div className="which">
      <label>
        <span>{say(['Choose pages', 'Seiten wählen'])}</span>
        <input aria-label={say(['Choose pages, for example 1-3, 8', 'Seiten wählen, zum Beispiel 1-3, 8'])} placeholder="1-3, 8" value={words} onChange={(event) => write(event.currentTarget.value)} onBlur={() => setWords('')} />
      </label>
      <button type="button" onClick={() => choose(Array.from({ length: count }, (_, at) => at))}>
        {say(['All', 'Alle'])}
      </button>
      <output>{chosen === 0 ? say(['No page chosen', 'Keine Seite gewählt']) : say([`${chosen} chosen`, `${chosen} gewählt`])}</output>
    </div>
  )
}

export function PagesPanel({ onClose }: { onClose?: () => void }) {
  const host = useHost()
  const say = useWords()
  const may = useMay('arrange')
  const mayTake = useSession(({ view }) => view.state?.allows.extract ?? true)
  const count = useSession(({ view }) => view.pages.length)
  const none = useFrame(({ sheets }) => sheets.size === 0)
  const [splitting, setSplitting] = useState(false)
  const [swapping, setSwapping] = useState<Picked | null>(null)
  const forPages = useForPages()
  const now = () => arranging(host)
  return (
    <PanelFrame words={ORGANISE} {...(onClose ? { onClose } : {})}>
      <Which />
      <div className="tool-list" role="group" aria-label={say(['Chosen pages', 'Gewählte Seiten'])}>
        <h3>{say(['Chosen pages', 'Gewählte Seiten'])}</h3>
        {Object.entries(forPages).map(([key, entry]) => (
          <Line key={key} {...entry} />
        ))}
      </div>
      <div className="tool-list" role="group" aria-label={say(['Replace with', 'Ersetzen durch'])}>
        <h3>{say(['Replace with', 'Ersetzen durch'])}</h3>
        <Sources kind="any" off={none || !may} onPicked={([picked]) => setSwapping(picked ?? null)} />
      </div>
      <div className="tool-list" role="group" aria-label={say(['Insert', 'Einfügen'])}>
        <h3>{none ? say(['Insert at the end', 'Am Ende einfügen']) : say(['Insert after the chosen pages', 'Nach den gewählten Seiten einfügen'])}</h3>
        <Sources kind="any" off={!may} onPicked={(picked) => void now().insert(picked)} />
        <Line words={['Blank page', 'Leere Seite']} icon={FilePlus} off={!may} run={() => now().blank()} />
      </div>
      <div className="tool-list" role="group" aria-label={say(['Whole file', 'Ganze Datei'])}>
        <h3>{say(['Whole file', 'Ganze Datei'])}</h3>
        <Line words={['Split', 'Aufteilen']} icon={Scissors} off={!mayTake || count < 2} run={() => setSplitting(true)} />
      </div>
      {swapping ? <SwapDialog picked={swapping} pages={chosenPages(host)} onClose={() => setSwapping(null)} /> : null}
      {splitting ? <SplitDialog onClose={() => setSplitting(false)} /> : null}
    </PanelFrame>
  )
}
