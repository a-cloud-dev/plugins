import { useEffect, useState } from 'react'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import { carriedText } from '../live/left.ts'
import type { Look } from '../live/roles.ts'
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
    bare: ['The copy is without the pictures that had not arrived.', 'In der Kopie fehlen die Bilder, die nicht angekommen waren.'] as const,
    long: ['This text is too long to be changed here. It stays whole in the file.', 'Dieser Text ist zu lang, um ihn hier zu ändern. In der Datei bleibt er vollständig.'] as const,
    heavy: ['These pictures are too large to copy to another board. On this board they can be pasted.', 'Diese Bilder sind zu groß, um sie auf ein anderes Board zu kopieren. Auf diesem Board lassen sie sich einfügen.'] as const,
    votes: ['Up to 400 things can be voted on. The first 400 are taken.', 'Abgestimmt werden kann über bis zu 400 Dinge. Genommen werden die ersten 400.'] as const,
    part: ['One of your changes was not accepted and was taken back.', 'Eine deiner Änderungen wurde nicht angenommen und zurückgenommen.'] as const,
  })[what]

function lastingOf({ state, saved, left, writes, closed }: Look): Words | null {
  if (state === 'cut') return ['No connection. You can go on, your changes follow later. Leave this page open, or keep a copy.', 'Keine Verbindung. Du kannst weiterarbeiten, deine Änderungen folgen später. Lass diese Seite offen oder sichere eine Kopie.']
  if (state === 'closed' && left && closed === 'updated') return ['This app was updated. Your last changes are not saved yet: keep a copy of them, then open the board again.', 'Diese App wurde aktualisiert. Deine letzten Änderungen sind noch nicht gespeichert: Sichere eine Kopie davon und öffne das Board dann neu.']
  if (state === 'closed' && left) return ['This board can no longer be changed here, and your last changes are not saved yet. Open it again, or keep a copy.', 'Dieses Board lässt sich hier nicht mehr ändern, und deine letzten Änderungen sind noch nicht gespeichert. Öffne es neu oder sichere eine Kopie.']
  if (state === 'closed') return ['This board can no longer be changed here. Open it again.', 'Dieses Board lässt sich hier nicht mehr ändern. Öffne es neu.']
  if (state === 'open' && !writes && left) return ['You may only look at this board now. Your last changes are not in it.', 'Du darfst dieses Board nur noch ansehen. Deine letzten Änderungen sind nicht darin.']
  if (saved === 'failed') return ['The board could not be saved just now. It is tried again.', 'Das Board ließ sich gerade nicht speichern. Es wird noch einmal versucht.']
  if (saved === 'missing') return ['Not saved yet: a picture on this board has not arrived. It is tried again. If it stays empty, delete it and add it once more.', 'Noch nicht gespeichert: Ein Bild auf diesem Board ist nicht angekommen. Es wird noch einmal versucht. Bleibt es leer, lösche es und füge es neu ein.']
  return saved === 'refused' ? ['The file no longer takes changes. Keep a copy of what is here.', 'Die Datei nimmt keine Änderungen mehr an. Sichere eine Kopie von dem, was hier ist.'] : null
}

export function waysOf({ state, saved, left, writes, closed }: Look, room: Session['room']): { mayCopy: boolean; mayReopen: boolean } {
  const isLost = left && (state === 'closed' || (state === 'open' && !writes))
  const isCarried = !left || (closed !== 'updated' && carriedText(room.left, room.whole().things) !== null)
  return { mayCopy: isLost || state === 'cut' || saved === 'refused', mayReopen: state === 'closed' && isCarried }
}

export function Notices({ session }: { session: Session }) {
  const say = useWords()
  const notice = useStore(session.extra, (extra) => extra.notice)
  const look = useStore(session.room.store, (held) => held)
  const [gone, setGone] = useState(0)
  useEffect(() => {
    if (!notice) return
    const timer = setTimeout(() => setGone(notice.nth), SHOWN_MS)
    return () => clearTimeout(timer)
  }, [notice])
  const lasting = lastingOf(look)
  const { mayCopy, mayReopen } = waysOf(look, session.room)
  const passing = notice && notice.nth > gone ? wordsOf(notice.what, notice.name) : null
  return (
    <div className="notices" role="status">
      {lasting ? <p>{say(lasting)}</p> : null}
      {mayCopy || mayReopen ? (
        <div className="ways">
          {mayCopy ? (
            <button type="button" className="ac-button ac-filled" onClick={() => void session.copy()}>
              {say(['Keep a copy', 'Kopie sichern'])}
            </button>
          ) : null}
          {mayReopen ? (
            <button type="button" className={mayCopy ? 'ac-button' : 'ac-button ac-filled'} onClick={session.again}>
              {say(['Open again', 'Neu öffnen'])}
            </button>
          ) : null}
        </div>
      ) : null}
      {passing ? <p key={notice?.nth}>{say(passing)}</p> : null}
    </div>
  )
}
