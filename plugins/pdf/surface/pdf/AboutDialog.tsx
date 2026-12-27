import { useState } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { Dialog } from '../ui/Dialog.tsx'
import { useHost, useMay, useSession } from './host.ts'
import type { About } from './model.ts'
import { sizeOf } from './rails/Attachments.tsx'
import { Signers } from './Signers.tsx'

const POINTS_PER_MM = 72 / 25.4

const FIELDS: readonly { of: 'title' | 'author' | 'subject' | 'keywords'; key: string; words: Words }[] = [
  { of: 'title', key: 'Title', words: ['Title', 'Titel'] },
  { of: 'author', key: 'Author', words: ['Author', 'Verfasser'] },
  { of: 'subject', key: 'Subject', words: ['Subject', 'Thema'] },
  { of: 'keywords', key: 'Keywords', words: ['Keywords', 'Stichwörter'] },
]

function Facts({ about }: { about: About }) {
  const say = useWords()
  const pages = useSession(({ view }) => view.pages)
  const [first] = pages
  const locale = say(['en', 'de'])
  const mm = (points: number) => new Intl.NumberFormat(locale, { maximumFractionDigits: 0 }).format(points / POINTS_PER_MM)
  const missing = about.fonts.filter(({ embedded }) => !embedded).map(({ name }) => name)
  const facts: readonly [Words, string | null][] = [
    [['Pages', 'Seiten'], String(pages.length)],
    [['Size of the first page', 'Größe der ersten Seite'], first ? `${mm(first.width)} × ${mm(first.height)} mm` : null],
    [['File size', 'Dateigröße'], sizeOf(about.size, locale)],
    [['PDF version', 'PDF-Version'], about.version],
    [['Made with', 'Erstellt mit'], about.creator],
    [['Written by', 'Geschrieben von'], about.producer],
    [['Fonts', 'Schriften'], [...new Set(about.fonts.map(({ name }) => name))].join(', ') || null],
    [['Fonts missing in the file', 'In der Datei fehlende Schriften'], [...new Set(missing)].join(', ') || null],
    [['Marked up for screen readers', 'Für Vorleseprogramme ausgezeichnet'], say(about.tagged ? ['Yes', 'Ja'] : ['No', 'Nein'])],
  ]
  return (
    <dl className="whole facts">
      {facts.map(([words, value]) =>
        value ? (
          <div key={words[0]}>
            <dt>{say(words)}</dt>
            <dd>{value}</dd>
          </div>
        ) : null,
      )}
    </dl>
  )
}

export function AboutDialog() {
  const { session, frame } = useHost()
  const say = useWords()
  const may = useMay('change')
  const about = useSession(({ view }) => view.about)
  const [typed, setTyped] = useState<Record<string, string>>({})
  const close = () => frame.set({ dialog: null })
  const keep = async () => {
    close()
    for (const { of, key } of FIELDS) {
      const value = typed[key]
      if (value !== undefined && value !== (about[of] ?? '')) await session.act({ on: 'file', do: 'about', key, value })
    }
  }
  return (
    <Dialog words={['Properties', 'Eigenschaften']} submit={may ? ['Save', 'Speichern'] : ['Close', 'Schließen']} onClose={close} onSubmit={() => void (may ? keep() : close())}>
      {FIELDS.map(({ of, key, words }) => (
        <label key={key}>
          <span>{say(words)}</span>
          <input className="ac-field" value={typed[key] ?? about[of] ?? ''} readOnly={!may} onChange={(event) => setTyped({ ...typed, [key]: event.currentTarget.value })} />
        </label>
      ))}
      <Signers />
      <Facts about={about} />
    </Dialog>
  )
}
