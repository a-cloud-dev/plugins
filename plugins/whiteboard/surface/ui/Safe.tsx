import { Component, useEffect, useState, type ReactNode } from 'react'
import { useWords } from '../core/words.ts'
import type { Area } from '../file/desk.ts'
import { carriedOf, carriedText, isLeft, NOTHING, type Carried } from '../live/left.ts'
import { rescued, type Session } from '../tools/session.ts'

export type Held = { session: Session | null }
const BARE: Carried = { left: NOTHING, seen: [] }

function useRescue(area: Area, { session }: Held) {
  const [mine] = useState((): Carried => (session ? { left: session.room.rest(), seen: session.room.whole().things } : BARE))
  const [brought, setBrought] = useState(BARE)
  const [isKept, setKept] = useState(false)
  const [isFailed, setFailed] = useState(false)
  useEffect(() => {
    const stop = area.onMessage(({ type, data }) => {
      if (type === 'carried') setBrought(carriedOf(data))
      if (type === 'kept') setKept(true)
    })
    area.send('stopped')
    return stop
  }, [area])
  const text = isLeft(mine.left) ? carriedText(mine.left, mine.seen) : null
  const isLeftHere = !isKept && isLeft([...brought.left, ...mine.left])
  const copy = async (): Promise<void> => {
    const upload = await rescued(area, { left: [...brought.left, ...mine.left], seen: [...brought.seen, ...mine.seen] })
    setFailed(upload === null)
    if (upload !== null) area.send('copy', upload)
  }
  return { isLeft: isLeftHere, isFailed, copy, mayReopen: isKept || text !== null || !isLeft(mine.left), again: () => area.send('again', isKept ? null : text) }
}

export function Stopped({ area, held }: { area: Area; held: Held }) {
  const say = useWords()
  const rescue = useRescue(area, held)
  return (
    <main className="stopped">
      <div role="alert">
        <p>{say(['This board could not be shown. The file is as it was saved last.', 'Dieses Board ließ sich nicht anzeigen. Die Datei ist so, wie sie zuletzt gespeichert wurde.'])}</p>
        {rescue.isLeft ? <p>{say(['Your last changes are not in it yet, but they are still here.', 'Deine letzten Änderungen sind noch nicht darin, aber noch hier.'])}</p> : null}
        {rescue.isFailed ? <p>{say(['The copy did not work. Try again.', 'Die Kopie hat nicht geklappt. Versuche es noch einmal.'])}</p> : null}
        <div className="ways">
          {rescue.isLeft ? (
            <button type="button" className={rescue.mayReopen ? 'ac-button' : 'ac-button ac-filled'} onClick={() => void rescue.copy()}>
              {say(['Keep a copy', 'Kopie sichern'])}
            </button>
          ) : null}
          {rescue.mayReopen ? (
            <button type="button" className="ac-button ac-filled" onClick={rescue.again}>
              {say(['Open again', 'Neu öffnen'])}
            </button>
          ) : null}
        </div>
      </div>
    </main>
  )
}

export class Safe extends Component<{ children: ReactNode; instead: () => ReactNode }, { stopped: boolean }> {
  override state = { stopped: false }
  static getDerivedStateFromError = () => ({ stopped: true })
  override render(): ReactNode {
    return this.state.stopped ? this.props.instead() : this.props.children
  }
}
