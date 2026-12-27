import { useEffect, useState, type ReactNode } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { Form } from '../../ui/Form.tsx'
import { openPanel, useHost, useMay, useSession } from '../host.ts'
import type { Box, Order } from '../model.ts'
import { reportOf } from '../report.ts'
import { LANGUAGES, type Judged } from '../rules.ts'
import { Where } from '../Where.tsx'
import { stemOf } from './ExportPanel.tsx'
import { Judgements } from './Judgements.tsx'
import { PanelFrame } from './Panel.tsx'

type Figure = { figure: number; page: number | null; box: Box | null; text: string | null }
type Told = { rules: Judged[]; figures: Figure[]; language: string | null }

const NAMELESS = /^\W*(anonymous|untitled|unbenannt)\W*$/i

function useTold(): { told: Told | null; failed: boolean } {
  const { session } = useHost()
  const view = useSession((state) => state.view)
  const [told, setTold] = useState<Told | null>(null)
  const [failed, setFailed] = useState(false)
  useEffect(() => {
    let gone = false
    const look = async () => {
      const answer = (await session.ready()) ? await session.ask<Told>({ ask: 'access' }) : null
      if (gone) return
      setFailed(!answer)
      if (answer) setTold(answer)
    }
    void look()
    return () => void (gone = true)
  }, [session, view])
  return { told, failed }
}

function Fix({ words, order }: { words: Words; order: Order }) {
  const { session } = useHost()
  const say = useWords()
  const [busy, setBusy] = useState(false)
  return (
    <button type="button" disabled={busy} onClick={() => (setBusy(true), void session.act(order).finally(() => setBusy(false)))}>
      {say(words)}
    </button>
  )
}

function Language({ now }: { now: string | null }) {
  const { session } = useHost()
  const say = useWords()
  const [code, setCode] = useState(now ?? say(['en', 'de']))
  return (
    <Form aria-label={say(['Language of the file', 'Sprache der Datei'])} onSubmit={() => void session.act({ on: 'access', do: 'language', code })}>
      <select aria-label={say(['Language of the file', 'Sprache der Datei'])} value={code} onChange={(event) => setCode(event.currentTarget.value)}>
        {LANGUAGES.map((entry) => (
          <option key={entry.code} value={entry.code}>
            {say(entry.words)}
          </option>
        ))}
      </select>
      <button type="submit">{say(['Set the language', 'Sprache festlegen'])}</button>
    </Form>
  )
}

function Title() {
  const { session, file } = useHost()
  const say = useWords()
  const held = useSession(({ view }) => view.about.title)
  const [title, setTitle] = useState(held && !NAMELESS.test(held) ? held : file.name.replace(/\.pdf$/i, ''))
  return (
    <Form aria-label={say(['Title', 'Titel'])} onSubmit={() => void (title.trim() && session.act({ on: 'access', do: 'title', title: title.trim() }))}>
      <input aria-label={say(['Title', 'Titel'])} value={title} onChange={(event) => setTitle(event.currentTarget.value)} />
      <button type="submit">{say(['Show this title', 'Diesen Titel anzeigen'])}</button>
    </Form>
  )
}

function Describe({ figure, at }: { figure: Figure; at: number }) {
  const { session, go } = useHost()
  const say = useWords()
  const [text, setText] = useState('')
  const { page, box } = figure
  const name = say([`Picture ${at + 1}`, `Bild ${at + 1}`])
  return (
    <Form aria-label={name} onSubmit={() => void (text.trim() && session.act({ on: 'access', do: 'describe', figure: figure.figure, text: text.trim() }))}>
      {page === null ? <b>{name}</b> : <button type="button" className="to-page" onClick={() => go({ page, ...(box ? { box } : {}) })}>{`${name}, ${say([`page ${page + 1}`, `Seite ${page + 1}`])}`}</button>}
      <input aria-label={say([`What ${name} shows`, `Was ${name} zeigt`])} placeholder={say(['What it shows', 'Was zu sehen ist'])} value={text} onChange={(event) => setText(event.currentTarget.value)} />
      <footer>
        <button type="submit">{say(['Keep', 'Übernehmen'])}</button>
        <Fix words={['Only decoration', 'Nur Schmuck']} order={{ on: 'access', do: 'decorate', figure: figure.figure }} />
      </footer>
    </Form>
  )
}

function Way({ rule, told }: { rule: string; told: Told }) {
  const host = useHost()
  const say = useWords()
  const may = useMay('change')
  if (rule === 'permission-flag') return <button type="button" onClick={() => openPanel(host, 'protect')}>{say(['Protect', 'Schützen'])}</button>
  if (!may) return null
  const ways: Record<string, ReactNode> = {
    'tagged-pdf': <Fix words={['Mark up by itself', 'Automatisch auszeichnen']} order={{ on: 'access', do: 'tag' }} />,
    'primary-language': <Language now={told.language} />,
    title: <Title />,
    'tab-order': <Fix words={['Follow the content', 'Dem Inhalt folgen']} order={{ on: 'access', do: 'tabOrder' }} />,
    'tagged-form-fields': <Fix words={['Mark up the fields', 'Felder auszeichnen']} order={{ on: 'access', do: 'fields' }} />,
    'field-descriptions': <button type="button" onClick={() => openPanel(host, 'form')}>{say(['Prepare a form', 'Formular vorbereiten'])}</button>,
    bookmarks: <Fix words={['From headings', 'Aus Überschriften']} order={{ on: 'file', do: 'bookmarksFromHeadings' }} />,
    'figures-alt-text': told.figures.map((figure, at) => (figure.text?.trim() ? null : <Describe key={figure.figure} figure={figure} at={at} />)),
  }
  return ways[rule] ?? null
}

function Report({ told }: { told: Told }) {
  const { session, saving, file } = useHost()
  const say = useWords()
  const [busy, setBusy] = useState(false)
  const pages = useSession(({ view }) => view.pages.length)
  const save = async () => {
    setBusy(true)
    const bytes = new TextEncoder().encode(reportOf(told.rules, { name: file.name, pages, at: new Date() }, say))
    await saving.export([{ name: `${stemOf(file.name)} ${say(['accessibility', 'Barrierefreiheit'])}.html`, bytes }], session.refuse)
    setBusy(false)
  }
  return (
    <section className="outcome" aria-label={say(['Report', 'Bericht'])}>
      <Where />
      <button type="button" disabled={busy} onClick={() => void save()}>
        {say(['Save a report', 'Bericht sichern'])}
      </button>
    </section>
  )
}

export function AccessPanel() {
  const say = useWords()
  const { told, failed } = useTold()
  const of = (status: Judged['status']) => told?.rules.filter((rule) => rule.status === status) ?? []
  const wrong = of('failed')
  const way = ({ rule }: Judged) => (told ? <Way rule={rule} told={told} /> : null)
  return (
    <PanelFrame words={['Accessibility', 'Barrierefreiheit']}>
      {!told && !failed ? <p role="status">{say(['Checking…', 'Wird geprüft …'])}</p> : null}
      {failed ? <p role="alert">{say(['This file cannot be checked.', 'Diese Datei lässt sich nicht prüfen.'])}</p> : null}
      {told ? (
        <>
          <p role="status">{wrong.length === 0 ? say(['Nothing left that a program can find. The points below only a person can judge.', 'Nichts mehr, was ein Programm finden kann. Die Punkte darunter kann nur ein Mensch beurteilen.']) : say([`${wrong.length} things to mend for people who listen to the file or use only the keyboard.`, `${wrong.length} Punkte zu beheben, für Menschen, die sich die Datei vorlesen lassen oder nur die Tastatur nutzen.`])}</p>
          <Judgements all={wrong} words={['To mend', 'Zu beheben']} way={way} open />
          <Judgements all={of('manual')} words={['Look yourself', 'Selbst ansehen']} way={way} open={wrong.length === 0} />
          <Judgements all={of('passed')} words={['Fine', 'In Ordnung']} way={way} open={false} />
          <Report told={told} />
        </>
      ) : null}
    </PanelFrame>
  )
}
