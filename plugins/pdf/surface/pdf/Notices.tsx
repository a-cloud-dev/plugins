import { CloudAlert, FileWarning, Lock, ShieldAlert } from 'lucide-react'
import { useEffect, useState, type ReactNode } from 'react'
import type { SaveState } from '../core/saving.ts'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import { formulaRefused } from './formulas.ts'
import { useFrame, useHost, useMay, useSession } from './host.ts'
import type { Notice } from './model.ts'

const REFUSED: Record<string, Words> = {
  read_only: ['This file can only be read.', 'Diese Datei lässt sich nur lesen.'],
  not_permitted: ['The author of this file does not allow that.', 'Das hat der Ersteller dieser Datei nicht erlaubt.'],
  password_wrong: ['That password is not right.', 'Das Passwort stimmt nicht.'],
  protection: ['The protection could not be set.', 'Der Schutz ließ sich nicht setzen.'],
  all_grey: ['Everything is grey already.', 'Es ist schon alles grau.'],
  unembedded: ['The file names a font that nobody but its maker has. Save the PDF anew from its source.', 'Die Datei nennt eine Schrift, die nur ihr Ersteller hat. Speichere das PDF aus der Vorlage neu.'],
  too_short: ['The other file does not have that many pages.', 'So viele Seiten hat die andere Datei nicht.'],
  too_many: ['At most 30 files can be made at once. Choose larger parts.', 'Es lassen sich höchstens 30 Dateien auf einmal erzeugen. Wähle größere Teile.'],
  'too many files wait to be used': ['Too many files were sent within an hour. Try again in a few minutes.', 'In der letzten Stunde wurden zu viele Dateien gesendet. Versuche es in einigen Minuten noch einmal.'],
  no_text: ['There is no text in this file. If it is a scan, let the text be recognised first.', 'In dieser Datei steht kein Text. Ist sie ein Scan, lass erst den Text erkennen.'],
  unloaded: ['PDF needs a part for this that could not be loaded. Check your connection and try again.', 'PDF braucht dafür einen Teil, der sich nicht laden ließ. Prüfe deine Verbindung und versuche es noch einmal.'],
  meanwhile: ['Someone else changed the file at this moment. Please do that again.', 'Jemand anderes hat die Datei gerade geändert. Mach das bitte noch einmal.'],
  reader: ['The text could not be recognised. Try again.', 'Der Text ließ sich nicht erkennen. Versuche es noch einmal.'],
  picture: ['This picture could not be read. PNG and JPEG work.', 'Dieses Bild ließ sich nicht lesen. PNG und JPEG gehen.'],
  signed: ['This file is signed. The change would make the signature invalid.', 'Diese Datei ist signiert. Die Änderung würde die Signatur ungültig machen.'],
  link_refused: ['This link leads out of the file in a way that is not opened here.', 'Dieser Verweis führt auf eine Weise aus der Datei, die hier nicht geöffnet wird.'],
}

const TOLD_MS = 5000

export function Bar({ children, alert = false }: { children: ReactNode; alert?: boolean }) {
  return (
    <div className="notice" role={alert ? 'alert' : 'status'}>
      {children}
    </div>
  )
}

const UNSAVED: Partial<Record<SaveState, Words>> = {
  conflict: ['Someone else saved this file while you were working on it. Your changes are still here, but they are not saved.', 'Jemand anderes hat diese Datei gespeichert, während du daran gearbeitet hast. Deine Änderungen sind noch hier, aber nicht gespeichert.'],
  refused: ['You may no longer change this file, or it was deleted. Your changes are still here, but they are not saved.', 'Du darfst diese Datei nicht mehr ändern, oder sie wurde gelöscht. Deine Änderungen sind noch hier, aber nicht gespeichert.'],
}

export function Unsaved() {
  const { saving, session } = useHost()
  const say = useWords()
  const { state } = useStore(saving.store, (held) => held)
  const words = UNSAVED[state]
  if (!words) return null
  return (
    <Bar alert>
      <CloudAlert size={16} aria-hidden />
      <p>{say(words)}</p>
      <button type="button" className="filled" onClick={() => void saving.copy(session.refuse)}>
        {say(['Keep my version as a copy', 'Meine Fassung als Kopie behalten'])}
      </button>
    </Bar>
  )
}

const CHANGING = new Set<string>(['edit', 'comment', 'sign', 'form', 'pages', 'protect', 'redact', 'scan'])

export function Reading() {
  const { file, saving, session } = useHost()
  const say = useWords()
  const wanted = useFrame(({ panel }) => panel !== null && CHANGING.has(panel))
  if (file.writable || !wanted) return null
  return (
    <Bar>
      <Lock size={16} aria-hidden />
      <p>{say(['PDF may only read this file. Open it from Files to change it, or work on a copy.', 'PDF darf diese Datei nur lesen. Öffne sie aus Dateien, um sie zu ändern, oder arbeite an einer Kopie.'])}</p>
      <button type="button" className="filled" onClick={() => void saving.copy(session.refuse)}>
        {say(['Work on a copy', 'An einer Kopie arbeiten'])}
      </button>
    </Bar>
  )
}

export function Lacking() {
  const { file, session } = useHost()
  const say = useWords()
  const lacking = useSession((state) => state.lacking)
  useEffect(() => {
    if (!lacking) return
    const again = () => void session.warm()
    addEventListener('online', again)
    return () => removeEventListener('online', again)
  }, [lacking, session])
  if (!lacking || !file.writable) return null
  return (
    <Bar alert>
      <CloudAlert size={16} aria-hidden />
      <p>{say(['You can read this file, but not change it yet: the tools for that could not be loaded. Check your connection.', 'Du kannst diese Datei lesen, aber noch nicht ändern: Die Werkzeuge dafür ließen sich nicht laden. Prüfe deine Verbindung.'])}</p>
      <button type="button" className="filled" onClick={() => void session.warm()}>
        {say(['Try again', 'Noch einmal versuchen'])}
      </button>
    </Bar>
  )
}

export function Crashed() {
  const { surface } = useHost()
  const say = useWords()
  const crashed = useSession((state) => state.crashed)
  if (!crashed) return null
  return (
    <Bar alert>
      <FileWarning size={16} aria-hidden />
      <p>{say(['The editor had to stop. The file is as it was saved last.', 'Der Editor musste anhalten. Die Datei ist so, wie sie zuletzt gespeichert wurde.'])}</p>
      <button type="button" className="filled" onClick={() => surface.send('again')}>
        {say(['Open again', 'Neu öffnen'])}
      </button>
    </Bar>
  )
}

export function Signed() {
  const say = useWords()
  const { session, frame } = useHost()
  const signed = useSession(({ view }) => session.signed || view.state?.signed === true)
  const checks = useSession((state) => state.checks)
  const [seen, setSeen] = useState(false)
  if (!signed || seen) return null
  const [first] = session.signatures
  const others = session.signatures.length - 1
  const claimed: Words = first?.name
    ? [`According to the file it is signed by ${first.name}${others > 0 ? ` and ${others} more` : ''}.`, `Laut Datei signiert von ${first.name}${others > 0 ? ` und ${others} weiteren` : ''}.`]
    : ['This file carries a digital signature.', 'Diese Datei trägt eine digitale Signatur.']
  const broken = checks?.includes('changed') === true
  const found: Words = broken
    ? ['The signed content does not match the signature: it was changed or damaged.', 'Der unterschriebene Inhalt passt nicht zur Unterschrift: Er wurde geändert oder beschädigt.']
    : ['Who that is was not checked. You are asked before a change.', 'Wer das ist, wurde nicht geprüft. Vor einer Änderung wirst du gefragt.']
  return (
    <Bar alert={broken}>
      <ShieldAlert size={16} aria-hidden />
      <p>{`${say(claimed)} ${say(found)}`}</p>
      <button type="button" onClick={() => frame.set({ dialog: 'about' })}>
        {say(['Details', 'Einzelheiten'])}
      </button>
      <button type="button" onClick={() => setSeen(true)}>
        {say(['Understood', 'Verstanden'])}
      </button>
    </Bar>
  )
}

export function Scripted() {
  const say = useWords()
  const names = useSession(({ view }) => view.fields.filter(({ script }) => script).map(({ name, hint }) => hint ?? name).join(', '))
  const may = useMay('fill')
  const [seen, setSeen] = useState(false)
  if (!names || !may || seen) return null
  return (
    <Bar>
      <ShieldAlert size={16} aria-hidden />
      <p>{say([`This form wants to work something out with a script of its own. Scripts never run here, so check these fields yourself: ${names}.`, `Dieses Formular will mit einem eigenen Skript rechnen. Skripte laufen hier nie, prüfe diese Felder also selbst: ${names}.`])}</p>
      <button type="button" onClick={() => setSeen(true)}>
        {say(['Understood', 'Verstanden'])}
      </button>
    </Bar>
  )
}

export function Cut() {
  const { session } = useHost()
  const say = useWords()
  const [seen, setSeen] = useState(session.whole)
  if (seen) return null
  return (
    <Bar alert>
      <FileWarning size={16} aria-hidden />
      <p>{say(['The end of this file is missing. Pages, letters or pictures may be wrong or absent. If you can, get the file again.', 'Das Ende dieser Datei fehlt. Seiten, Buchstaben oder Bilder können falsch sein oder fehlen. Hol die Datei wenn möglich noch einmal.'])}</p>
      <button type="button" onClick={() => setSeen(true)}>
        {say(['Understood', 'Verstanden'])}
      </button>
    </Bar>
  )
}

export function Printing() {
  const say = useWords()
  const printing = useFrame((held) => held.printing)
  if (!printing) return null
  const { done, of, stop } = printing
  return (
    <Bar>
      <p>{say([`Getting ready to print: page ${done} of ${of}`, `Druck wird vorbereitet: Seite ${done} von ${of}`])}</p>
      <progress max={of} value={done} aria-hidden />
      <button type="button" onClick={stop}>
        {say(['Cancel', 'Abbrechen'])}
      </button>
    </Bar>
  )
}

function wordsOf(notice: Notice): Words | null {
  if (notice.kind === 'undrawn') return [`The letter “${notice.letter}” is missing in the font and was left out.`, `Der Buchstabe „${notice.letter}“ fehlt in der Schrift und wurde weggelassen.`]
  if (notice.kind === 'stays') return ['This file is signed, so its earlier version stays inside it. What you removed is no longer shown, but it can still be found in the file.', 'Diese Datei ist signiert, darum bleibt ihre frühere Fassung darin erhalten. Was du entfernt hast, wird nicht mehr gezeigt, lässt sich in der Datei aber noch finden.']
  if (notice.kind !== 'elsewhere') return null
  const { bookmarks, attachments, comments } = notice
  return [`The removed words also stand in ${bookmarks} bookmarks, ${attachments} attached files and ${comments} comments.`, `Die entfernten Wörter stehen auch in ${bookmarks} Lesezeichen, ${attachments} angehängten Dateien und ${comments} Kommentaren.`]
}

export function Notices() {
  const { session } = useHost()
  const say = useWords()
  const notices = useSession((state) => state.notices)
  const words = notices.map(wordsOf).filter((held) => held !== null)
  if (words.length === 0) return null
  return (
    <Bar>
      <p>{words.map(say).join(' ')}</p>
      <button type="button" onClick={() => session.store.set({ notices: [] })}>
        {say(['Understood', 'Verstanden'])}
      </button>
    </Bar>
  )
}

export function Told() {
  const { session, frame } = useHost()
  const say = useWords()
  const refused = useSession((state) => state.refused)
  const told = useFrame((held) => held.told)
  useEffect(() => {
    if (!refused && !told) return
    const timer = setTimeout(() => {
      session.store.set({ refused: null })
      frame.set({ told: null })
    }, TOLD_MS)
    return () => clearTimeout(timer)
  }, [refused, told, session, frame])
  const code = refused?.split(':')[0] ?? ''
  const text = code === 'formula' ? say(formulaRefused(refused ?? '')) : refused ? (REFUSED[code] ? say(REFUSED[code]) : `${say(['That did not work', 'Das hat nicht geklappt'])}: ${refused.replace(/^failed: /, '')}`) : told
  return text ? (
    <div className="toast" role="status">
      {text}
    </div>
  ) : null
}
