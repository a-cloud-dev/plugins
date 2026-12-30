import '@a-cloud/ui/surface.css'
import { useEffect, useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { LocaleContext, speakerOf, useWords } from './core/words.ts'
import type { Area } from './file/desk.ts'
import { begin, type Session } from './tools/session.ts'
import { Board } from './ui/Board.tsx'
import { nameOf } from './ui/Outline.tsx'
import { Safe, Stopped, type Held } from './ui/Safe.tsx'
import './whiteboard.css'

function useSession(area: Area, held: Held, say: ReturnType<typeof useWords>) {
  const host = useRef<HTMLDivElement>(null)
  const [session, setSession] = useState<Session | null>(null)
  const [isBroken, setBroken] = useState(false)
  useEffect(() => {
    const place = host.current
    if (!place) return
    let stop = (): void => undefined
    begin(area, place, (thing) => (thing.text === '' ? nameOf(thing, say) : thing.text)).then(
      (made) => {
        held.session = made
        const fit = (): void => made.stage.size(place.clientWidth, place.clientHeight, devicePixelRatio)
        const watch = new ResizeObserver(fit)
        watch.observe(place)
        fit()
        made.editor.show()
        setSession(made)
        void made.room.start().catch(() => setBroken(true))
        area.onFocus(() => place.focus())
        place.focus()
        stop = () => {
          watch.disconnect()
          made.room.stop()
        }
      },
      () => setBroken(true),
    )
    return () => stop()
  }, [area])
  return { host, session, isBroken }
}

function Shown({ area, held }: { area: Area; held: Held }) {
  const say = useWords()
  const { host, session, isBroken } = useSession(area, held, say)
  if (isBroken) return <Stopped area={area} held={held} />
  return (
    <main className="board" aria-busy={session === null}>
      <div ref={host} className="stage" onPointerDown={({ currentTarget }) => currentTarget.classList.remove('keyed')} onKeyUp={({ currentTarget, key }) => key === 'Tab' && currentTarget.classList.add('keyed')} tabIndex={0} role="application" aria-label={say(['Board. Tab goes from one thing to the next, the arrow keys move it, Enter writes in it.', 'Board. Mit Tab geht es von einem Ding zum nächsten, die Pfeiltasten verschieben es, mit Eingabe schreibst du hinein.'])} />
      {session ? <Board session={session} /> : <p className="hint">{say(['The board is opening …', 'Das Board wird geöffnet …'])}</p>}
    </main>
  )
}

function Root({ area }: { area: Area }) {
  const [held] = useState<Held>({ session: null })
  const [locale, setLocale] = useState(area.theme.locale)
  useEffect(() => area.onTheme((theme) => setLocale(theme.locale)), [area])
  return (
    <LocaleContext value={locale}>
      <Safe instead={() => <Stopped area={area} held={held} />}>
        <Shown area={area} held={held} />
      </Safe>
    </LocaleContext>
  )
}

export default function draw(area: Area): void {
  document.title = speakerOf(area.theme.locale)(['Board', 'Board'])
  const root = document.createElement('div')
  root.id = 'root'
  document.body.append(root)
  createRoot(root).render(<Root area={area} />)
}
