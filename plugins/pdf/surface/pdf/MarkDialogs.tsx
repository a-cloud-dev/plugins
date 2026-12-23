import { useState } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { Dialog } from '../ui/Dialog.tsx'
import { useFrame, useHost, useSession } from './host.ts'
import { Colors } from './LookPicker.tsx'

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
        <input type="number" min={1} max={count} value={from} onChange={(event) => setFrom(Math.max(1, Number(event.currentTarget.value) || 1))} />
      </label>
      <label>
        <span>{say(['To page', 'Bis Seite'])}</span>
        <input type="number" min={1} max={count} value={to} onChange={(event) => setTo(Number(event.currentTarget.value) || count)} />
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
  const [texts, setTexts] = useState(['', '', '', '', '<<1>>', ''])
  const [last, setLast] = useState(4)
  const [size, setSize] = useState(9)
  const close = () => frame.set({ dialog: null })
  const put = (at: number, text: string) => setTexts(texts.map((held, place) => (place === at ? text : held)))
  const keep = () => {
    close()
    void session.act({ on: 'mark', do: 'header', pages: range.pages, texts, size, color: '#1d2433', first: range.from })
  }
  const tokens = [
    { token: '<<1>>', words: ['Page number', 'Seitenzahl'] },
    { token: '<<1 of n>>', words: ['Page of pages', 'Seite von Seiten'] },
    { token: '<<Bates Number#6#1##>>', words: ['Running number 000001', 'Laufende Nummer 000001'] },
    { token: say(['<<yyyy-mm-dd>>', '<<dd.mm.yyyy>>']), words: ['Date', 'Datum'] },
  ] as const
  return (
    <Dialog words={['Header and page numbers', 'Kopfzeile und Seitenzahlen']} submit={['Add', 'Hinzufügen']} onClose={close} onSubmit={keep} more={useClearing('header')}>
      {PLACES.map((words, at) => (
        <label key={words[0]}>
          <span>{say(words)}</span>
          <input value={texts[at]} onFocus={() => setLast(at)} onChange={(event) => put(at, event.currentTarget.value)} />
        </label>
      ))}
      <div className="whole tools" role="group" aria-label={say(['Insert', 'Einfügen'])}>
        {tokens.map(({ token, words }) => (
          <button key={token} type="button" className="control labelled" onClick={() => put(last, `${texts[last]}${token}`)}>
            + {say(words)}
          </button>
        ))}
      </div>
      <Range range={range} />
      <label>
        <span>{say(['Size', 'Größe'])}</span>
        <input type="number" min={4} max={72} value={size} onChange={(event) => setSize(Number(event.currentTarget.value) || 9)} />
      </label>
    </Dialog>
  )
}

function WatermarkDialog() {
  const { session, frame } = useHost()
  const say = useWords()
  const range = useRange()
  const [text, setText] = useState(say(['DRAFT', 'ENTWURF']))
  const [size, setSize] = useState(72)
  const [opacity, setOpacity] = useState(25)
  const [turned, setTurned] = useState(45)
  const [color, setColor] = useState('#d92d20')
  const [behind, setBehind] = useState(false)
  const close = () => frame.set({ dialog: null })
  const keep = () => {
    if (!text.trim()) return
    close()
    void session.act({ on: 'mark', do: 'watermark', pages: range.pages, text, size, color, opacity: opacity / 100, turned, behind })
  }
  return (
    <Dialog words={['Watermark', 'Wasserzeichen']} submit={['Add', 'Hinzufügen']} onClose={close} onSubmit={keep} more={useClearing('watermark')}>
      <label className="whole">
        <span>{say(['Text', 'Text'])}</span>
        <input value={text} onChange={(event) => setText(event.currentTarget.value)} />
      </label>
      <label>
        <span>{say(['Size', 'Größe'])}</span>
        <input type="number" min={8} max={300} value={size} onChange={(event) => setSize(Number(event.currentTarget.value) || 72)} />
      </label>
      <label>
        <span>{say(['Angle', 'Winkel'])}</span>
        <input type="number" min={-180} max={180} value={turned} onChange={(event) => setTurned(Number(event.currentTarget.value) || 0)} />
      </label>
      <label>
        <span>{say([`Strength ${opacity} %`, `Deckkraft ${opacity} %`])}</span>
        <input type="range" min={5} max={100} value={opacity} onChange={(event) => setOpacity(Number(event.currentTarget.value))} />
      </label>
      <label className="check">
        <input type="checkbox" checked={behind} onChange={(event) => setBehind(event.currentTarget.checked)} />
        {say(['Behind the page', 'Hinter der Seite'])}
      </label>
      <div className="whole">
        <Colors value={color} onChange={setColor} />
      </div>
      <Range range={range} />
    </Dialog>
  )
}

function AimDialog() {
  const { session, frame } = useHost()
  const say = useWords()
  const writer = useFrame((held) => held.writer)
  const count = useSession((state) => state.view.pages.length)
  const [way, setWay] = useState<'url' | 'page'>('url')
  const [address, setAddress] = useState('https://')
  const [page, setPage] = useState(1)
  const close = () => frame.set({ writer: null })
  if (writer?.tool !== 'link') return null
  const good = way === 'page' || /^(https?:\/\/|mailto:)\S+\w/.test(address)
  const keep = () => {
    if (!good) return
    close()
    void session.act({ on: 'content', do: 'addLink', page: writer.page, area: writer.box, to: way === 'url' ? { url: address } : { page: Math.min(count, page) - 1 } })
  }
  return (
    <Dialog words={['Where does the link lead?', 'Wohin führt der Verweis?']} submit={['Add', 'Hinzufügen']} onClose={close} onSubmit={keep}>
      <label className="whole">
        <span>{say(['Goal', 'Ziel'])}</span>
        <select value={way} onChange={(event) => setWay(event.currentTarget.value as typeof way)}>
          <option value="url">{say(['Web or mail address', 'Web- oder Mailadresse'])}</option>
          <option value="page">{say(['Page of this file', 'Seite dieser Datei'])}</option>
        </select>
      </label>
      {way === 'url' ? (
        <label className="whole">
          <span>{say(['Address', 'Adresse'])}</span>
          <input type="url" value={address} aria-invalid={!good} onChange={(event) => setAddress(event.currentTarget.value.trim())} />
        </label>
      ) : (
        <label>
          <span>{say(['Page', 'Seite'])}</span>
          <input type="number" min={1} max={count} value={page} onChange={(event) => setPage(Math.max(1, Number(event.currentTarget.value) || 1))} />
        </label>
      )}
    </Dialog>
  )
}

export function MarkDialogs() {
  const dialog = useFrame((frame) => frame.dialog)
  const aiming = useFrame((frame) => frame.writer?.tool === 'link')
  if (aiming) return <AimDialog />
  if (dialog === 'header') return <HeaderDialog />
  return dialog === 'watermark' ? <WatermarkDialog /> : null
}
