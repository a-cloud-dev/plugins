import { useState } from 'react'
import { useWords } from '../core/words.ts'
import { Dialog } from '../ui/Dialog.tsx'
import { useHost } from './host.ts'
import { spansOf } from './layout.ts'
import type { Picked } from './picked.ts'

export function SwapDialog({ picked, pages, onClose }: { picked: Picked; pages: readonly number[]; onClose: () => void }) {
  const { session } = useHost()
  const say = useWords()
  const [from, setFrom] = useState(1)
  const old = spansOf(pages)
  const next = pages.length === 1 ? String(from) : `${from}-${from + pages.length - 1}`
  const swap = () => {
    onClose()
    void session.act({ on: 'sheet', do: 'swap', pages, name: picked.name, from: from - 1 }, picked.bytes)
  }
  return (
    <Dialog words={['Replace pages', 'Seiten ersetzen']} submit={['Replace', 'Ersetzen']} onClose={onClose} onSubmit={swap}>
      <label className="whole">
        <span>{say([`First page to take from “${picked.name}”`, `Erste Seite aus „${picked.name}“`])}</span>
        <input type="number" min={1} value={from} onChange={(event) => setFrom(Math.max(1, Math.round(Number(event.currentTarget.value)) || 1))} />
      </label>
      <p className="whole soft">{say([`Page ${old} becomes page ${next} of the other file. Comments, links and form fields stay where they are.`, `Aus Seite ${old} wird Seite ${next} der anderen Datei. Kommentare, Verweise und Formularfelder bleiben an ihrem Platz.`])}</p>
    </Dialog>
  )
}
