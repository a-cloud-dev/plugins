import { useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { Dialog } from '../../ui/Dialog.tsx'
import { Form } from '../../ui/Form.tsx'
import { useFrame, useHost, useMay, useSession } from '../host.ts'
import type { Box, Hit } from '../model.ts'
import { stemOf } from '../stem.ts'
import { Where } from '../Where.tsx'
import { PanelFrame } from './Panel.tsx'

const PATTERNS: readonly { name: string; words: Words }[] = [
  { name: 'email', words: ['Mail addresses', 'Mailadressen'] },
  { name: 'phone', words: ['Phone numbers', 'Telefonnummern'] },
  { name: 'iban', words: ['Bank accounts (IBAN)', 'Kontonummern (IBAN)'] },
  { name: 'credit-card', words: ['Credit cards', 'Kreditkarten'] },
  { name: 'date', words: ['Dates', 'Datumsangaben'] },
]

function partsOf(hits: readonly Hit[]): { page: number; boxes: Box[] }[] {
  const pages = new Map<number, Box[]>()
  for (const { page, boxes } of hits) pages.set(page, [...(pages.get(page) ?? []), ...boxes])
  return [...pages].map(([page, boxes]) => ({ page, boxes }))
}

export function BlackDialog() {
  const { session, saving, frame, file } = useHost()
  const say = useWords()
  const [clean, setClean] = useState(true)
  const [busy, setBusy] = useState(false)
  const close = () => frame.set({ dialog: null })
  const make = async () => {
    setBusy(true)
    const bytes = await session.export('black', { clean })
    const name = `${stemOf(file.name)}${say([' redacted', ' geschwärzt'])}.pdf`
    if (bytes) await saving.export([{ name, bytes }], session.refuse)
    close()
  }
  return (
    <Dialog words={['Remove what is marked', 'Markiertes entfernen']} submit={busy ? ['Working…', 'Wird erstellt …'] : ['Make a redacted copy', 'Geschwärzte Kopie anlegen']} onClose={close} onSubmit={() => void (busy || make())}>
      <p className="whole">
        {say([
          'Words and parts of pictures under the marks are taken out for good, not only covered. The result is a new file. This one stays as it is, with its older versions, so share only the copy.',
          'Wörter und Bildteile unter den Markierungen werden endgültig entfernt, nicht nur verdeckt. Das Ergebnis ist eine neue Datei. Diese hier bleibt mit ihren älteren Fassungen, wie sie ist: Gib also nur die Kopie weiter.',
        ])}
      </p>
      <Where />
      <label className="whole check">
        <input type="checkbox" className="ac-checkbox" checked={clean} onChange={(event) => setClean(event.currentTarget.checked)} />
        {say(['Also remove comments, attached files, details about the file and hidden content', 'Auch Kommentare, angehängte Dateien, Angaben zur Datei und Verborgenes entfernen'])}
      </label>
      {clean ? null : <p className="whole soft">{say(['The words may still be in comments, bookmarks or attached files.', 'Die Wörter können noch in Kommentaren, Lesezeichen oder angehängten Dateien stehen.'])}</p>}
    </Dialog>
  )
}

function useMarking() {
  const { session } = useHost()
  const [told, setTold] = useState<number | null>(null)
  const [busy, setBusy] = useState(false)
  const mark = async (collect: () => Promise<Hit[]>) => {
    setBusy(true)
    const hits = (await session.ready()) ? await collect() : []
    if (hits.length > 0) await session.act({ on: 'mark', do: 'cover', parts: partsOf(hits) })
    setTold(hits.length)
    setBusy(false)
  }
  const words = (text: string) =>
    mark(async () => {
      const hits: Hit[] = []
      await session.find(text, { exact: false, whole: false, from: 0 }, (more) => void hits.push(...more))
      return hits
    })
  const pattern = (name: string) =>
    mark(async () => {
      const pages = session.store.get().view.pages.length
      const hits: Hit[] = []
      for (let page = 0; page < pages; page += 1) hits.push(...((await session.ask<Hit[]>({ ask: 'pattern', page, name })) ?? []))
      return hits
    })
  return { told, busy, words, pattern }
}

export function RedactPanel() {
  const { session, frame } = useHost()
  const say = useWords()
  const may = useMay('change')
  const page = useFrame((held) => held.page)
  const marks = useSession((state) => state.view.state?.redactions ?? 0)
  const { told, busy, words, pattern } = useMarking()
  const [text, setText] = useState('')
  const off = !may || busy
  return (
    <PanelFrame words={['Redact', 'Schwärzen']}>
      <p className="soft">{say(['Mark words, or draw a box around a picture. Nothing is removed until you make the copy.', 'Markiere Wörter oder zieh einen Rahmen um ein Bild. Entfernt wird erst, wenn du die Kopie anlegst.'])}</p>
      <Form aria-label={say(['Find and mark', 'Suchen und markieren'])} onSubmit={() => void (text.trim() && !off && words(text.trim()))}>
        <label>
          <span>{say(['Mark this everywhere', 'Das überall markieren'])}</span>
          <input type="search" value={text} onChange={(event) => setText(event.currentTarget.value)} />
        </label>
        <button type="submit" disabled={off || !text.trim()}>
          {say(['Find and mark', 'Suchen und markieren'])}
        </button>
      </Form>
      <div className="tool-list" role="group" aria-label={say(['Mark all', 'Alle markieren'])}>
        <h3>{say(['Mark all', 'Alle markieren'])}</h3>
        {PATTERNS.map(({ name, words: label }) => (
          <button key={name} type="button" disabled={off} onClick={() => void pattern(name)}>
            {say(label)}
          </button>
        ))}
        <button type="button" disabled={off} onClick={() => void session.act({ on: 'mark', do: 'coverPages', pages: [page] })}>
          {say([`All of page ${page + 1}`, `Die ganze Seite ${page + 1}`])}
        </button>
      </div>
      <p role="status">
        {busy ? say(['Searching…', 'Wird gesucht …']) : told === null ? null : say([`${told} found and marked.`, `${told} gefunden und markiert.`])}
      </p>
      <div className="choices">
        <button type="button" className="filled" disabled={off || marks === 0} onClick={() => frame.set({ dialog: 'black' })}>
          {say(['Remove what is marked', 'Markiertes entfernen'])}
        </button>
        <button type="button" disabled={off || marks === 0} onClick={() => void session.act({ on: 'mark', do: 'uncover' })}>
          {say(['Take back all marks', 'Alle Markierungen zurücknehmen'])}
        </button>
      </div>
    </PanelFrame>
  )
}
