import { CloudAlert, X } from 'lucide-react'
import { useState, type ReactNode } from 'react'
import { copiedAs, isPlain, listed, lossWords } from '../core/keeping.ts'
import type { Saving } from '../core/saving.ts'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'

const CONFLICT: Words = [
  'Someone else saved this file while you were editing. Your changes are still here, but they are not saved.',
  'Jemand anderes hat diese Datei gespeichert, während du daran gearbeitet hast. Deine Änderungen sind noch hier, aber nicht gespeichert.',
]
const PLAIN: Words = ['This kind of file keeps only plain text and values. Formatting and formulas need another format.', 'Diese Art Datei behält nur Text und Werte. Formatierungen und Formeln brauchen ein anderes Format.']
const UNWRITABLE: Words = ['This kind of file can be read here, but not written. Go on in a copy in another format.', 'Diese Art Datei kann hier gelesen, aber nicht geschrieben werden. Arbeite in einer Kopie in einem anderen Format weiter.']

const GONE: Words = ['You can no longer change this file: your access was taken back, or the file was deleted.', 'Du kannst diese Datei nicht mehr ändern: Dein Zugriff wurde zurückgenommen, oder die Datei wurde gelöscht.']
const UNSAVED: Words = ['Your latest changes are still here, but they are not saved.', 'Deine letzten Änderungen sind noch hier, aber nicht gespeichert.']

function Notice({ text, children }: { text: string; children: ReactNode }) {
  return (
    <div className="notice" role="alert">
      <CloudAlert size={16} aria-hidden />
      <p>{text}</p>
      {children}
    </div>
  )
}

function CopyButton({ saving, words }: { saving: Saving; words: Words }) {
  const say = useWords()
  return (
    <button type="button" className="ac-button ac-filled" onClick={() => void saving.copy()}>
      {say(words)}
    </button>
  )
}

function Held({ saving, name }: { saving: Saving; name: string }) {
  const say = useWords()
  const losses = useStore(saving.store, (held) => held.losses)
  if (!losses) {
    const format = copiedAs(name)
    return (
      <Notice text={say(UNWRITABLE)}>
        <CopyButton saving={saving} words={[`Go on as .${format || 'docx'}`, `Als .${format || 'docx'} weiterarbeiten`]} />
      </Notice>
    )
  }
  const what = listed(
    losses.map((loss) => say(lossWords(loss))),
    say(['and', 'und']),
  )
  return (
    <Notice text={say([`Saving here would drop from this file: ${what}. Nothing has been saved yet.`, `Beim Speichern ginge aus dieser Datei verloren: ${what}. Noch ist nichts gespeichert.`])}>
      <button type="button" className="ac-button" onClick={() => saving.accept()}>
        {say(['Save here anyway', 'Trotzdem hier speichern'])}
      </button>
      <CopyButton saving={saving} words={['Go on in a copy', 'In einer Kopie weiterarbeiten']} />
    </Notice>
  )
}

function Gone({ saving }: { saving: Saving }) {
  const say = useWords()
  const isUnsaved = useStore(saving.store, (held) => held.waiting)
  const [ready, setReady] = useState<{ give: () => Promise<void> } | null>(null)
  const save = async () => {
    if (ready) return ready.give()
    const give = await saving.rescue()
    setReady(give && { give })
  }
  return (
    <Notice text={isUnsaved ? `${say(GONE)} ${say(UNSAVED)}` : say(GONE)}>
      {isUnsaved ? (
        <button type="button" className="ac-button ac-filled" onClick={() => void save()}>
          {ready ? say(['Ready, save now', 'Fertig, jetzt sichern']) : say(['Save to this device', 'Auf diesem Gerät sichern'])}
        </button>
      ) : null}
    </Notice>
  )
}

function Plain({ saving }: { saving: Saving }) {
  const say = useWords()
  const [seen, setSeen] = useState(false)
  const edited = useStore(saving.store, (held) => held.edited)
  if (seen || !edited) return null
  const close = say(['Close', 'Schließen'])
  return (
    <Notice text={say(PLAIN)}>
      <CopyButton saving={saving} words={['Go on in a copy', 'In einer Kopie weiterarbeiten']} />
      <button type="button" className="ac-icon-button" title={close} aria-label={close} onClick={() => setSeen(true)}>
        <X size={16} aria-hidden />
      </button>
    </Notice>
  )
}

export function Notices({ saving, name }: { saving: Saving; name: string }) {
  const say = useWords()
  const state = useStore(saving.store, (held) => held.state)
  if (state === 'conflict') {
    return (
      <Notice text={say(CONFLICT)}>
        <CopyButton saving={saving} words={['Keep my version as a copy', 'Meine Fassung als Kopie behalten']} />
      </Notice>
    )
  }
  if (state === 'gone') return <Gone saving={saving} />
  if (state === 'held') return <Held saving={saving} name={name} />
  return isPlain(name) ? <Plain saving={saving} /> : null
}
