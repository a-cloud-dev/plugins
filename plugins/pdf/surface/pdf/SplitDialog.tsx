import { useState } from 'react'
import { useWords } from '../core/words.ts'
import { Dialog } from '../ui/Dialog.tsx'
import { useHost, useSession } from './host.ts'
import { stemOf } from './panels/ExportPanel.tsx'

export function SplitDialog({ onClose }: { onClose: () => void }) {
  const { session, saving, file } = useHost()
  const say = useWords()
  const pages = useSession((state) => state.view.pages.length)
  const chapters = useSession((state) => state.view.bookmarks.length)
  const [way, setWay] = useState<'every' | 'bytes' | 'bookmarks'>('every')
  const [every, setEvery] = useState(1)
  const [size, setSize] = useState(5)
  const [busy, setBusy] = useState(false)
  const split = async () => {
    setBusy(true)
    const parts = await session.split(way === 'every' ? { every } : way === 'bytes' ? { bytes: size * 1_000_000 } : {})
    if (parts) await saving.export(parts.map((bytes, at) => ({ name: `${stemOf(file.name)} ${at + 1}.pdf`, bytes }))).catch((cause: unknown) => session.refuse(cause))
    onClose()
  }
  return (
    <Dialog words={['Split into files', 'In Dateien aufteilen']} submit={busy ? ['Working…', 'Wird erstellt …'] : ['Split', 'Aufteilen']} onClose={onClose} onSubmit={() => void (busy || split())}>
      <label className="whole">
        <span>{say(['Split', 'Teilen'])}</span>
        <select value={way} onChange={(event) => setWay(event.currentTarget.value as typeof way)}>
          <option value="every">{say(['after a number of pages', 'nach einer Zahl von Seiten'])}</option>
          <option value="bytes">{say(['by size', 'nach Größe'])}</option>
          {chapters > 0 ? <option value="bookmarks">{say(['at the bookmarks', 'an den Lesezeichen'])}</option> : null}
        </select>
      </label>
      {way === 'every' ? (
        <label>
          <span>{say(['Pages in each file', 'Seiten je Datei'])}</span>
          <input type="number" min={1} max={pages - 1} value={every} onChange={(event) => setEvery(Math.max(1, Number(event.currentTarget.value) || 1))} />
        </label>
      ) : null}
      {way === 'bytes' ? (
        <label>
          <span>{say(['Megabytes at most', 'Höchstens Megabyte'])}</span>
          <input type="number" min={1} value={size} onChange={(event) => setSize(Math.max(1, Number(event.currentTarget.value) || 1))} />
        </label>
      ) : null}
      {way === 'every' ? <p className="whole soft">{say([`Makes ${Math.ceil(pages / every)} files.`, `Ergibt ${Math.ceil(pages / every)} Dateien.`])}</p> : null}
    </Dialog>
  )
}
