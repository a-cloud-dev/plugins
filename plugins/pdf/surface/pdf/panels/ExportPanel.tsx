import { useState } from 'react'
import { MOST_FILES } from '../../core/saving.ts'
import { useWords, type Words } from '../../core/words.ts'
import { useHost, useSession } from '../host.ts'
import { sizeOf } from '../rails/Attachments.tsx'
import { pagePictures } from '../pictures.ts'
import type { Bytes } from '../model.ts'
import { spreadsheetOf } from '../spreadsheet.ts'
import { Where } from '../Where.tsx'
import { PanelFrame } from './Panel.tsx'

type Format = { as: string; extension: string; name: string; words: Words }

const FORMATS: readonly Format[] = [
  { as: 'docx', extension: 'docx', name: 'Word', words: ['Text to go on writing', 'Text zum Weiterschreiben'] },
  { as: 'xlsx', extension: 'xlsx', name: 'Excel', words: ['Tables with numbers to count on, one sheet for each page', 'Tabellen mit Zahlen zum Rechnen, ein Blatt je Seite'] },
  { as: 'pptx', extension: 'pptx', name: 'PowerPoint', words: ['One slide for each page', 'Eine Folie je Seite'] },
  { as: 'html', extension: 'html', name: 'HTML', words: ['Web page', 'Webseite'] },
  { as: 'rtf', extension: 'rtf', name: 'RTF', words: ['Rich text', 'Rich-Text'] },
  { as: 'md', extension: 'md', name: 'Markdown', words: ['Markdown', 'Markdown'] },
  { as: 'txt', extension: 'txt', name: 'TXT', words: ['Only the words', 'Nur die Wörter'] },
]
const DATA: readonly Format[] = [
  { as: 'csv', extension: 'csv', name: 'CSV', words: ['What is in the form', 'Was im Formular steht'] },
  { as: 'xfdf', extension: 'xfdf', name: 'XFDF', words: ['Comments and form, for other PDF programs', 'Kommentare und Formular, für andere PDF-Programme'] },
]

const PICTURES: Format = { as: 'png', extension: 'png', name: 'PNG', words: ['A picture of each page', 'Ein Bild von jeder Seite'] }

const PAGED = new Set([PICTURES.as, 'xlsx'])
const MANY: Words = [`A picture of each page, for files of up to ${MOST_FILES} pages`, `Ein Bild von jeder Seite, bei Dateien mit bis zu ${MOST_FILES} Seiten`]

export const stemOf = (name: string): string => name.replace(/\.pdf$/i, '')

export function ExportPanel() {
  const { session, saving, file } = useHost()
  const say = useWords()
  const [busy, setBusy] = useState<string | null>(null)
  const [page, setPage] = useState(0)
  const fields = useSession((state) => state.view.fields.length)
  const pages = useSession((state) => state.view.pages.length)
  const make = async ({ as, extension }: Format) => {
    setBusy(as)
    setPage(0)
    if (as === PICTURES.as) {
      const made = await pagePictures(session, stemOf(file.name), setPage)
      if (made.length > 0) await saving.export(made, session.refuse)
      return setBusy(null)
    }
    const bytes = as === 'xlsx' ? await spreadsheetOf(session, say, setPage) : await session.export(as)
    if (bytes) await saving.export([{ name: `${stemOf(file.name)}.${extension}`, bytes }], session.refuse)
    setBusy(null)
  }
  return (
    <PanelFrame words={['Export', 'Exportieren']}>
      <Where />
      <p className="soft">{say(['This PDF stays as it is. Several pictures always go to Files.', 'Dieses PDF bleibt, wie es ist. Mehrere Bilder kommen immer in „Dateien“.'])}</p>
      <ul className="formats">
        {[...FORMATS, PICTURES, ...DATA.filter(({ as }) => as !== 'csv' || fields > 0)].map((format) => (
          <li key={format.as}>
            <button type="button" disabled={busy !== null || (format.as === PICTURES.as && pages > MOST_FILES)} aria-busy={busy === format.as} onClick={() => void make(format)}>
              <b>{format.name}</b>
              <small>{busy === format.as ? (PAGED.has(busy) && page > 0 ? say([`Page ${page} of ${pages}`, `Seite ${page} von ${pages}`]) : say(['Working…', 'Wird erstellt …'])) : say(format.as === PICTURES.as && pages > MOST_FILES ? MANY : format.words)}</small>
            </button>
          </li>
        ))}
      </ul>
    </PanelFrame>
  )
}

export function CompressPanel() {
  const { session, saving, file } = useHost()
  const say = useWords()
  const [busy, setBusy] = useState(false)
  const [level, setLevel] = useState<'small' | 'smallest' | null>(null)
  const [made, setMade] = useState<Bytes | null>(null)
  const locale = say(['en', 'de'])
  const make = async (as: 'small' | 'smallest') => {
    setBusy(true)
    setLevel(as)
    setMade(await session.export(as))
    setBusy(false)
  }
  const smaller = made && made.length < file.size
  const levels = [
    { as: 'small', words: ['Good pictures', 'Gute Bilder'] },
    { as: 'smallest', words: ['As small as possible', 'So klein wie möglich'] },
  ] as const
  return (
    <PanelFrame words={['Make smaller', 'Verkleinern']}>
      <p>{say([`This file has ${sizeOf(file.size, locale)}.`, `Diese Datei hat ${sizeOf(file.size, locale)}.`])}</p>
      <div className="choices">
        {levels.map(({ as, words }) => (
          <button key={as} type="button" aria-pressed={level === as} disabled={busy} onClick={() => void make(as)}>
            {say(words)}
          </button>
        ))}
      </div>
      <Where />
      {busy ? <p role="status">{say(['Working…', 'Wird erstellt …'])}</p> : null}
      {made && !busy ? (
        <div role="status" className="outcome">
          <p>{smaller ? say([`Now ${sizeOf(made.length, locale)}, ${Math.round((1 - made.length / file.size) * 100)} % less.`, `Jetzt ${sizeOf(made.length, locale)}, ${Math.round((1 - made.length / file.size) * 100)} % weniger.`]) : say(['This file cannot be made smaller.', 'Diese Datei lässt sich nicht verkleinern.'])}</p>
          {smaller ? (
            <button type="button" className="filled" onClick={() => void saving.export([{ name: `${stemOf(file.name)}.pdf`, bytes: made }], session.refuse)}>
              {say(['Save as a new file', 'Als neue Datei sichern'])}
            </button>
          ) : null}
        </div>
      ) : null}
    </PanelFrame>
  )
}
