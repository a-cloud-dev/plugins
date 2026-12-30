import { useEffect, useState } from 'react'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import type { Notice, Session } from '../tools/session.ts'

const SHOWN_MS = 6000

const wordsOf = (what: Notice, name: string): Words =>
  ({
    kind: ['This kind of file cannot be put on the board.', 'Diese Art von Datei lässt sich nicht auf das Board legen.'] as const,
    size: ['This picture is too large. Up to 40 MB are possible.', 'Dieses Bild ist zu groß. Möglich sind bis zu 40 MB.'] as const,
    full: ['The pictures on this board are at their limit of 60 MB. Delete one, or start another board.', 'Die Bilder auf diesem Board haben die Grenze von 60 MB erreicht. Lösche eines oder beginne ein weiteres Board.'] as const,
    sent: ['The picture did not arrive. Try again.', 'Das Bild ist nicht angekommen. Versuche es noch einmal.'] as const,
    much: ['That is too much at once. Up to 5,000 things are possible.', 'Das ist zu viel auf einmal. Möglich sind bis zu 5.000 Dinge.'] as const,
    taken: [`${name} is writing here right now.`, `${name} schreibt hier gerade.`] as const,
    frames: ['Draw a frame first. Every frame is then shown on its own.', 'Zeichne zuerst einen Rahmen. Jeder Rahmen wird dann einzeln gezeigt.'] as const,
    making: ['One moment, the board is being drawn …', 'Einen Moment, das Board wird gezeichnet …'] as const,
    nothing: ['There is nothing on this board yet.', 'Auf diesem Board ist noch nichts.'] as const,
    missing: ['Some pictures have not arrived yet. Try again in a moment.', 'Einige Bilder sind noch nicht da. Versuche es gleich noch einmal.'] as const,
    unmade: ['That did not work. Try again.', 'Das hat nicht geklappt. Versuche es noch einmal.'] as const,
    unopened: ['This link could not be opened.', 'Dieser Link ließ sich nicht öffnen.'] as const,
    part: ['One of your changes was not accepted and was taken back.', 'Eine deiner Änderungen wurde nicht angenommen und zurückgenommen.'] as const,
  })[what]

export function Notices({ session }: { session: Session }) {
  const say = useWords()
  const notice = useStore(session.extra, (extra) => extra.notice)
  const { state, saved } = useStore(session.room.store, (look) => look)
  const [gone, setGone] = useState(0)
  useEffect(() => {
    if (!notice) return
    const timer = setTimeout(() => setGone(notice.nth), SHOWN_MS)
    return () => clearTimeout(timer)
  }, [notice])
  const lasting: Words | null =
    state === 'cut'
      ? ['No connection. You can go on, your changes follow later. Leave this page open.', 'Keine Verbindung. Du kannst weiterarbeiten, deine Änderungen folgen später. Lass diese Seite offen.']
      : state === 'closed'
        ? ['This board can no longer be changed here. Open it again.', 'Dieses Board lässt sich hier nicht mehr ändern. Öffne es neu.']
        : saved === 'failed'
          ? ['The board could not be saved just now. It is tried again.', 'Das Board ließ sich gerade nicht speichern. Es wird noch einmal versucht.']
          : saved === 'missing'
            ? ['Not saved yet: a picture on this board has not arrived. It is tried again. If it stays empty, delete it and add it once more.', 'Noch nicht gespeichert: Ein Bild auf diesem Board ist nicht angekommen. Es wird noch einmal versucht. Bleibt es leer, lösche es und füge es neu ein.']
          : saved === 'refused'
            ? ['The file no longer takes changes. Copy what you need to another board.', 'Die Datei nimmt keine Änderungen mehr an. Kopiere, was du brauchst, auf ein anderes Board.']
            : null
  const passing = notice && notice.nth > gone ? wordsOf(notice.what, notice.name) : null
  return (
    <div className="notices" role="status">
      {lasting ? <p>{say(lasting)}</p> : null}
      {state === 'closed' ? (
        <button type="button" className="ac-button ac-filled" onClick={() => session.area.send('again')}>
          {say(['Open again', 'Neu öffnen'])}
        </button>
      ) : null}
      {passing ? <p key={notice?.nth}>{say(passing)}</p> : null}
    </div>
  )
}
