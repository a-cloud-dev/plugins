import { useEffect, useRef, useState, type KeyboardEvent } from 'react'
import { mended, type Mended } from '../core/mending.ts'
import { useWords, type Words } from '../core/words.ts'

export type Text = { text: string; lang: string | null }
type Props<T extends Text> = { texts: readonly T[]; onShow: (text: T) => void; onMend: (text: T, change: Mended, now: string) => void; about?: (text: T) => Words }

function Field({ shown, focus, onLeave, onNext }: { shown: Text; focus: boolean; onLeave: (text: string) => void; onNext: () => void }) {
  const say = useWords()
  const [text, setText] = useState(shown.text)
  const field = useRef<HTMLTextAreaElement>(null)
  const kept = useRef(shown.text)
  const leave = () => {
    if (text === kept.current) return
    kept.current = text
    onLeave(text)
  }
  useEffect(() => {
    if (focus) field.current?.focus({ preventScroll: true })
  }, [focus])
  const last = useRef(leave)
  last.current = leave
  useEffect(() => () => last.current(), [])
  const press = (event: KeyboardEvent) => {
    if (event.ctrlKey || event.metaKey) leave()
    if (event.key !== 'Enter' || event.nativeEvent.isComposing) return
    event.preventDefault()
    leave()
    onNext()
  }
  return <textarea ref={field} className="ac-field proof" spellCheck lang={shown.lang ?? undefined} value={text} aria-label={say(['Text to check', 'Text zum Prüfen'])} onChange={(event) => setText(shown.text.includes('\n') ? event.currentTarget.value : event.currentTarget.value.replaceAll('\n', ''))} onKeyDown={press} onBlur={leave} />
}

export function Proof<T extends Text>({ texts, onShow, onMend, about }: Props<T>) {
  const say = useWords()
  const [at, setAt] = useState(0)
  const [moved, setMoved] = useState(false)
  const show = useRef(onShow)
  show.current = onShow
  const place = Math.min(at, texts.length - 1)
  const shown = texts[place]
  const first = useRef(shown)
  first.current = shown
  useEffect(() => {
    if (moved && first.current) show.current(first.current)
  }, [place, moved])
  if (!shown) return <p className="soft">{say(['There is no text to check yet.', 'Es gibt noch keinen Text zu prüfen.'])}</p>
  const go = (to: number) => {
    setMoved(true)
    setAt(Math.max(0, Math.min(texts.length - 1, to)))
  }
  const leave = (text: string) => {
    const change = mended(shown.text, text)
    if (change) onMend(shown, change, text)
  }
  return (
    <>
      <p className="soft">{say(['Office brings no dictionary for this text. Your browser checks it with its own: if its spell check is on, it underlines wrong words, and a right click or a long press offers better ones.', 'Office bringt für diesen Text kein Wörterbuch mit. Dein Browser prüft ihn mit seinem eigenen: Ist seine Rechtschreibprüfung an, unterstreicht er falsche Wörter, und ein Rechtsklick oder langes Drücken schlägt bessere vor.'])}</p>
      <Field key={`${place}:${shown.text}`} shown={shown} focus={moved} onLeave={leave} onNext={() => go(place + 1)} />
      {about ? <p className="soft">{say(about(shown))}</p> : null}
      <div className="line">
        <button type="button" className="ac-button" disabled={place === 0} onClick={() => go(place - 1)}>
          {say(['Back', 'Zurück'])}
        </button>
        <output>{say([`${place + 1} of ${texts.length}`, `${place + 1} von ${texts.length}`])}</output>
        <button type="button" className="ac-button" disabled={place === texts.length - 1} onClick={() => go(place + 1)}>
          {say(['Next', 'Weiter'])}
        </button>
      </div>
    </>
  )
}
