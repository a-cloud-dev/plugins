import { useEffect, useRef, useState, type ReactNode } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { openPanel, useHost, useMay, useSession } from '../host.ts'
import { lacksBleed, PRESS, quieted, verdict, type Pressed } from '../press.ts'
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

function Mend({ order, words, onMend }: { order: 'thicken' | 'mix'; words: Words; onMend: () => void }) {
  const { session } = useHost()
  const say = useWords()
  const may = useMay('change')
  const [busy, setBusy] = useState(false)
  if (!may) return null
  return (
    <button type="button" disabled={busy} onClick={() => (onMend(), setBusy(true), void session.act({ on: 'press', do: order }).finally(() => setBusy(false)))}>
      {busy ? say(['Changing…', 'Wird geändert …']) : say(words)}
    </button>
  )
}

function Copy({ told }: { told: Pressed }) {
  const { session, saving, file } = useHost()
  const say = useWords()
  const [busy, setBusy] = useState(false)
  const lacks = lacksBleed(told.rules)
  const [chosen, setChosen] = useState<boolean | null>(null)
  const bleed = lacks !== 'no' && (chosen ?? lacks === 'narrow')
  const save = async () => {
    setBusy(true)
    const bytes = await session.export('press', { bleed })
    if (bytes) await saving.export([{ name: `${stemOf(file.name)} ${say(['print', 'Druck'])}.pdf`, bytes }], session.refuse)
    setBusy(false)
  }
  return (
    <section className="outcome" aria-label={say(['Copy for the printer', 'Kopie für die Druckerei'])}>
      {lacks === 'no' ? null : (
        <label className="check">
          <input type="checkbox" checked={bleed} onChange={(event) => setChosen(event.currentTarget.checked)} />
          <span>{say(['Add 3 mm of bleed: the edge of every page is mirrored outwards', '3 mm Beschnitt ergänzen: Der Rand jeder Seite wird nach außen gespiegelt'])}</span>
        </label>
      )}
      <Where />
      <button type="button" className="filled" disabled={busy} onClick={() => void save()}>
        {busy ? say(['Saving…', 'Wird gesichert …']) : say(['Save a copy', 'Kopie sichern'])}
      </button>
    </section>
  )
}

function Judging({ told }: { told: Pressed }) {
  const say = useWords()
  const host = useHost()
  const pages = useSession(({ view }) => view.pages.length)
  const of = (status: Judged['status']) => quieted(told.rules, pages).filter((rule) => rule.status === status)
  const more: Record<string, string> = {
    fonts: told.fonts.slice(0, NAMED).join(', '),
    spots: told.spots.slice(0, NAMED).join(', '),
    coarse: told.coarsest === null ? '' : say([`The coarsest has ${told.coarsest} dots.`, `Das gröbste hat ${told.coarsest} Punkte.`]),
  }
  const ways: Record<string, ReactNode> = {
    thin: <Mend order="thicken" words={['Make them 0.25 points', 'Auf 0,25 Punkt verstärken']} onMend={() => void (mending.current = 'thin')} />,
    spots: (
      <>
        <span>{more.spots}</span>
        {told.mixable ? <Mend order="mix" words={['Mix from the printing inks', 'Aus Druckfarben mischen']} onMend={() => void (mending.current = 'spots')} /> : null}
      </>
    ),
    locked: (
      <button type="button" onClick={() => openPanel(host, 'protect')}>
        {say(['Protect', 'Schützen'])}
      </button>
    ),
  }
  const way = ({ rule }: Judged) => ways[rule] ?? (more[rule] ? <span>{more[rule]}</span> : null)
  const wrong = of('failed')
  const verdictLine = useRef<HTMLParagraphElement>(null)
  const mending = useRef<string | null>(null)
  useEffect(() => {
    const isThin = told.rules.some(({ rule, status }) => rule === 'thin' && status !== 'passed')
    const isOpen = mending.current === 'spots' ? told.mixable : isThin
    if (!mending.current || isOpen) return
    mending.current = null
    verdictLine.current?.focus()
  }, [told])
  return (
    <>
      <p ref={verdictLine} role="status" tabIndex={-1}>
        {say(verdict(told.rules))}
      </p>
      <Judgements all={wrong} rules={PRESS} words={['To mend', 'Zu beheben']} way={way} open />
      <Judgements all={of('manual')} rules={PRESS} words={['Look yourself', 'Selbst ansehen']} way={way} open />
      <Judgements all={of('passed')} rules={PRESS} words={['Fine', 'In Ordnung']} way={way} open={wrong.length === 0} />
      {told.fonts.length > 0 || lacksBleed(told.rules) !== 'no' ? <Copy told={told} /> : null}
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
