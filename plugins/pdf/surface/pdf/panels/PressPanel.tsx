import { useEffect, useState } from 'react'
import { useWords } from '../../core/words.ts'
import { useHost, useMay, useSession } from '../host.ts'
import { PRESS, quieted, verdict, type Pressed } from '../press.ts'
import type { Judged } from '../rules.ts'
import { Where } from '../Where.tsx'
import { stemOf } from './ExportPanel.tsx'
import { Judgements } from './Judgements.tsx'
import { PanelFrame } from './Panel.tsx'

const NAMED = 8

function useTold(): Pressed | 'failed' | null {
  const { session } = useHost()
  const view = useSession((state) => state.view)
  const [told, setTold] = useState<Pressed | 'failed' | null>(null)
  useEffect(() => {
    let gone = false
    const look = async () => {
      const answer = (await session.ready()) ? await session.ask<Pressed>({ ask: 'press' }) : null
      if (!gone) setTold(answer ?? 'failed')
    }
    void look()
    return () => void (gone = true)
  }, [session, view])
  return told
}

function Grey() {
  const { session } = useHost()
  const say = useWords()
  const may = useMay('change')
  const [busy, setBusy] = useState(false)
  if (!may) return null
  return (
    <section className="outcome" aria-label={say(['Colours', 'Farben'])}>
      <p>{say(['Printing in black and white? All colours and pictures become grey. You can undo it.', 'Druck in Schwarzweiß? Alle Farben und Bilder werden grau. Du kannst es rückgängig machen.'])}</p>
      <button type="button" disabled={busy} onClick={() => (setBusy(true), void session.act({ on: 'press', do: 'grey' }).finally(() => setBusy(false)))}>
        {busy ? say(['Changing…', 'Wird geändert …']) : say(['Turn everything grey', 'Alles in Grau umwandeln'])}
      </button>
    </section>
  )
}

function Copy() {
  const { session, saving, file } = useHost()
  const say = useWords()
  const [busy, setBusy] = useState(false)
  const save = async () => {
    setBusy(true)
    const bytes = await session.export('press')
    if (bytes) await saving.export([{ name: `${stemOf(file.name)} ${say(['print', 'Druck'])}.pdf`, bytes }], session.refuse)
    setBusy(false)
  }
  return (
    <section className="outcome" aria-label={say(['Copy for the printer', 'Kopie für die Druckerei'])}>
      <Where />
      <button type="button" className="filled" disabled={busy} onClick={() => void save()}>
        {busy ? say(['Saving…', 'Wird gesichert …']) : say(['Save a copy with fonts', 'Kopie mit Schriften sichern'])}
      </button>
    </section>
  )
}

function Judging({ told }: { told: Pressed }) {
  const say = useWords()
  const pages = useSession(({ view }) => view.pages.length)
  const of = (status: Judged['status']) => quieted(told.rules, pages).filter((rule) => rule.status === status)
  const more: Record<string, string> = {
    fonts: told.fonts.slice(0, NAMED).join(', '),
    spots: told.spots.slice(0, NAMED).join(', '),
    coarse: told.coarsest === null ? '' : say([`The coarsest has ${told.coarsest} dots.`, `Das gröbste hat ${told.coarsest} Punkte.`]),
  }
  const way = ({ rule }: Judged) => (more[rule] ? <span>{more[rule]}</span> : null)
  const wrong = of('failed')
  return (
    <>
      <p role="status">{say(verdict(told.rules))}</p>
      <Judgements all={wrong} rules={PRESS} words={['To mend', 'Zu beheben']} way={way} open />
      <Judgements all={of('manual')} rules={PRESS} words={['Look yourself', 'Selbst ansehen']} way={way} open />
      <Judgements all={of('passed')} rules={PRESS} words={['Fine', 'In Ordnung']} way={way} open={wrong.length === 0} />
      {told.fonts.length > 0 ? <Copy /> : null}
      <Grey />
    </>
  )
}

export function PressPanel() {
  const say = useWords()
  const told = useTold()
  return (
    <PanelFrame words={['Check for printing', 'Druck prüfen']}>
      {told === null ? <p role="status">{say(['Checking…', 'Wird geprüft …'])}</p> : null}
      {told === 'failed' ? <p role="alert">{say(['This file cannot be checked.', 'Diese Datei lässt sich nicht prüfen.'])}</p> : null}
      {told && told !== 'failed' ? <Judging told={told} /> : null}
    </PanelFrame>
  )
}
