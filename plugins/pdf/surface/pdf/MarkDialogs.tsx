import { useState } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { Dialog } from '../ui/Dialog.tsx'
import { Distance, MoreSettings } from './Distance.tsx'
import { useHeaderHabit, useWatermarkHabit } from './habits.ts'
import { useFrame, useHost, useSession } from './host.ts'
import { Colors } from './LookPicker.tsx'
import { pickedFiles, type Picked } from './picked.ts'
import { SetPicker } from './Sets.tsx'

const PLACES: readonly Words[] = [
  ['Top left', 'Oben links'],
  ['Top centre', 'Oben Mitte'],
  ['Top right', 'Oben rechts'],
  ['Bottom left', 'Unten links'],
  ['Bottom centre', 'Unten Mitte'],
  ['Bottom right', 'Unten rechts'],
]

function useRange() {
  const count = useSession((state) => state.view.pages.length)
  const [from, setFrom] = useState(1)
  const [to, setTo] = useState(count)
  const pages = Array.from({ length: Math.max(0, Math.min(to, count) - from + 1) }, (_, at) => from - 1 + at)
  return { count, from, setFrom, to, setTo, pages }
}

function Range({ range: { count, from, setFrom, to, setTo } }: { range: ReturnType<typeof useRange> }) {
  const say = useWords()
  return (
    <>
      <label>
        <span>{say(['From page', 'Von Seite'])}</span>
        <input type="number" className="ac-field" min={1} max={count} value={from} onChange={(event) => setFrom(Math.max(1, Number(event.currentTarget.value) || 1))} />
      </label>
      <label>
        <span>{say(['To page', 'Bis Seite'])}</span>
        <input type="number" className="ac-field" min={1} max={count} value={to} onChange={(event) => setTo(Number(event.currentTarget.value) || count)} />
      </label>
    </>
  )
}

function useClearing(kind: 'header' | 'watermark') {
  const { session, frame } = useHost()
  const say = useWords()
  return (
    <button
      type="button"
      className="ac-button"
      onClick={() => {
        frame.set({ dialog: null })
        void session.act({ on: 'mark', do: 'clear', kind })
      }}
    >
      {say(['Remove', 'Entfernen'])}
    </button>
  )
}

function HeaderDialog() {
  const { session, frame } = useHost()
  const say = useWords()
  const range = useRange()
  const { how, change, keep, sets } = useHeaderHabit()
  const { texts, size, color, face, upright, side, shrink } = how
  const [last, setLast] = useState(4)
  const [first, setFirst] = useState<number | null>(null)
  const close = () => frame.set({ dialog: null })
  const put = (at: number, text: string) => change({ texts: texts.map((held, place) => (place === at ? text : held)) })
  const add = () => {
    keep()
    close()
    void session.act({ on: 'mark', do: 'header', pages: range.pages, texts, size, color, first: first ?? range.from, face, margins: [upright, upright, side, side], shrink })
  }
  const tokens = [
    { token: '<<1>>', words: ['Page number', 'Seitenzahl'] },
    { token: '<<1 of n>>', words: ['Page of pages', 'Seite von Seiten'] },
    { token: '<<Bates Number#6#1##>>', words: ['Running number 000001', 'Laufende Nummer 000001'] },
    { token: say(['<<yyyy-mm-dd>>', '<<dd.mm.yyyy>>']), words: ['Date', 'Datum'] },
  ] as const
  return (
    <Dialog words={['Header and page numbers', 'Kopfzeile und Seitenzahlen']} submit={['Add', 'Hinzufügen']} onClose={close} onSubmit={add} more={useClearing('header')}>
      <SetPicker sets={sets} />
      {PLACES.map((words, at) => (
        <label key={words[0]}>
          <span>{say(words)}</span>
          <input className="ac-field" value={texts[at]} onFocus={() => setLast(at)} onChange={(event) => put(at, event.currentTarget.value)} />
        </label>
      ))}
      <div className="whole tools" role="group" aria-label={say(['Insert', 'Einfügen'])}>
        {tokens.map(({ token, words }) => (
          <button key={token} type="button" className="ac-button ac-compact" onClick={() => put(last, `${texts[last]}${token}`)}>
            + {say(words)}
          </button>
        ))}
      </div>
      <Range range={range} />
      <label>
        <span>{say(['Size', 'Größe'])}</span>
        <input type="number" className="ac-field" min={4} max={72} value={size} onChange={(event) => change({ size: Number(event.currentTarget.value) || 9 })} />
      </label>
      <label>
        <span>{say(['Count from', 'Zählen ab'])}</span>
        <input type="number" className="ac-field" min={1} value={first ?? range.from} onChange={(event) => setFirst(Math.max(1, Number(event.currentTarget.value) || 1))} />
      </label>
      <div className="whole">
        <Colors value={color} onChange={(chosen) => change({ color: chosen })} />
      </div>
      <MoreSettings>
        <label>
          <span>{say(['Font', 'Schrift'])}</span>
          <select className="ac-field" value={face} onChange={(event) => change({ face: event.currentTarget.value })}>
            <option value="sans">Helvetica</option>
            <option value="serif">Times</option>
            <option value="mono">Courier</option>
          </select>
        </label>
        <label className="check">
          <input type="checkbox" className="ac-checkbox" checked={shrink} onChange={(event) => change({ shrink: event.currentTarget.checked })} />
          {say(['Make the page smaller, so nothing is covered', 'Seite verkleinern, damit nichts verdeckt wird'])}
        </label>
        <Distance words={['From top and bottom, mm', 'Von oben und unten, mm']} points={upright} least={0} onChange={(points) => change({ upright: points })} />
        <Distance words={['From left and right, mm', 'Von links und rechts, mm']} points={side} least={0} onChange={(points) => change({ side: points })} />
      </MoreSettings>
    </Dialog>
  )
}

function WatermarkDialog() {
  const { session, frame } = useHost()
  const say = useWords()
  const range = useRange()
  const { how, change, keep, sets } = useWatermarkHabit()
  const { text, size, opacity, turned, color, behind, share, right, up } = how
  const [picture, setPicture] = useState<Picked | null>(null)
  const close = () => frame.set({ dialog: null })
  const choose = async () => {
    const [chosen] = await pickedFiles('image/png,image/jpeg')
    if (!chosen) return
    setPicture(chosen)
    change({ turned: 0 })
  }
  const add = () => {
    if (!picture && !text.trim()) return
    keep()
    close()
    const mark = { on: 'mark', pages: range.pages, opacity: opacity / 100, turned, behind, offset: [right, up] } as const
    void (picture ? session.act({ ...mark, do: 'watermarkPicture', name: picture.name, scale: share / 100 }, picture.bytes) : session.act({ ...mark, do: 'watermark', text, size, color }))
  }
  return (
    <Dialog words={['Watermark', 'Wasserzeichen']} submit={['Add', 'Hinzufügen']} onClose={close} onSubmit={add} more={useClearing('watermark')}>
      <SetPicker sets={sets} />
      <div className="whole tools">
        <button type="button" className="ac-button ac-compact" onClick={() => void choose()}>
          {picture ? picture.name : say(['Use a picture instead', 'Stattdessen ein Bild nehmen'])}
        </button>
        {picture ? (
          <button type="button" className="ac-button ac-compact" onClick={() => setPicture(null)}>
            {say(['Text instead', 'Stattdessen Text'])}
          </button>
        ) : null}
      </div>
      {picture ? (
        <label>
          <span>{say(['Size in % of the page', 'Größe in % der Seite'])}</span>
          <input type="number" className="ac-field" min={5} max={200} value={share} onChange={(event) => change({ share: Math.max(5, Number(event.currentTarget.value) || 50) })} />
        </label>
      ) : (
        <>
          <label className="whole">
            <span>{say(['Text', 'Text'])}</span>
            <input className="ac-field" value={text} onChange={(event) => change({ text: event.currentTarget.value })} />
          </label>
          <label>
            <span>{say(['Size', 'Größe'])}</span>
            <input type="number" className="ac-field" min={8} max={300} value={size} onChange={(event) => change({ size: Number(event.currentTarget.value) || 72 })} />
          </label>
        </>
      )}
      <label>
        <span>{say(['Angle', 'Winkel'])}</span>
        <input type="number" className="ac-field" min={-180} max={180} value={turned} onChange={(event) => change({ turned: Number(event.currentTarget.value) || 0 })} />
      </label>
      <label>
        <span>{say([`Strength ${opacity} %`, `Deckkraft ${opacity} %`])}</span>
        <input type="range" min={5} max={100} value={opacity} onChange={(event) => change({ opacity: Number(event.currentTarget.value) })} />
      </label>
      <label className="check">
        <input type="checkbox" className="ac-checkbox" checked={behind} onChange={(event) => change({ behind: event.currentTarget.checked })} />
        {say(['Behind the page', 'Hinter der Seite'])}
      </label>
      {picture ? null : (
        <div className="whole">
          <Colors value={color} onChange={(chosen) => change({ color: chosen })} />
        </div>
      )}
      <Range range={range} />
      <MoreSettings>
        <Distance words={['Right of the middle, mm', 'Rechts der Mitte, mm']} points={right} onChange={(points) => change({ right: points })} />
        <Distance words={['Above the middle, mm', 'Über der Mitte, mm']} points={up} onChange={(points) => change({ up: points })} />
      </MoreSettings>
    </Dialog>
  )
}

export function MarkDialogs() {
  const dialog = useFrame((frame) => frame.dialog)
  if (dialog === 'header') return <HeaderDialog />
  return dialog === 'watermark' ? <WatermarkDialog /> : null
}
