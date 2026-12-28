import { useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { useHost, useMay, useSession } from '../host.ts'
import { PanelFrame } from './Panel.tsx'
import { Form } from '../../ui/Form.tsx'

const ALLOW: readonly { value: string; words: Words }[] = [
  { value: 'none', words: ['Nothing', 'Nichts'] },
  { value: 'fill', words: ['Fill in and sign', 'Ausfüllen und unterschreiben'] },
  { value: 'comment', words: ['Comment, fill in and sign', 'Kommentieren, ausfüllen und unterschreiben'] },
  { value: 'pages', words: ['Arrange pages', 'Seiten anordnen'] },
  { value: 'most', words: ['Everything except taking out pages', 'Alles außer Seiten entnehmen'] },
]

function Password({ words, value, onChange }: { words: Words; value: string; onChange: (value: string) => void }) {
  const say = useWords()
  return (
    <label>
      <span>{say(words)}</span>
      <input type="password" autoComplete="new-password" value={value} onChange={(event) => onChange(event.currentTarget.value)} />
    </label>
  )
}

function Protected({ owner }: { owner: boolean }) {
  const { session } = useHost()
  const say = useWords()
  const [password, setPassword] = useState('')
  const remove = () => void session.act({ on: 'file', do: 'unprotect' })
  if (owner)
    return (
      <>
        <p>{say(['This file is protected.', 'Diese Datei ist geschützt.'])}</p>
        <button type="button" onClick={remove}>
          {say(['Remove the protection', 'Schutz entfernen'])}
        </button>
      </>
    )
  return (
    <Form
      aria-label={say(['Change the protection', 'Schutz ändern'])}
      onSubmit={() => {
        void session.unlock(password)
      }}
    >
      <p>{say(['This file is protected. To change that, enter the password for changes.', 'Diese Datei ist geschützt. Um das zu ändern, gib das Passwort für Änderungen ein.'])}</p>
      <Password words={['Password for changes', 'Passwort für Änderungen']} value={password} onChange={setPassword} />
      <button type="submit" className="filled">
        {say(['Unlock', 'Entsperren'])}
      </button>
    </Form>
  )
}

function Protecting() {
  const { session } = useHost()
  const say = useWords()
  const may = useMay('protect')
  const [open, setOpen] = useState('')
  const [again, setAgain] = useState('')
  const [limits, setLimits] = useState(false)
  const [change, setChange] = useState('')
  const [allow, setAllow] = useState('fill')
  const [print, setPrint] = useState(true)
  const [copy, setCopy] = useState(true)
  const [wrong, setWrong] = useState<Words | null>(null)
  const protect = () => {
    if (open !== again) return setWrong(['The two passwords are not the same.', 'Die beiden Passwörter sind nicht gleich.'])
    if (limits && (!change || change === open)) return setWrong(['Limits need a password of their own.', 'Einschränkungen brauchen ein eigenes Passwort.'])
    if (!open && !limits) return setWrong(['Enter a password.', 'Gib ein Passwort ein.'])
    setWrong(null)
    void session.act({ on: 'file', do: 'protect', open: open || null, change: limits ? change : null, print: limits && !print ? 'none' : 'high', allow: limits ? allow : 'most', copy: !limits || copy })
  }
  return (
    <Form
      aria-label={say(['Protect with a password', 'Mit Passwort schützen'])}
      onSubmit={() => {
        protect()
      }}
    >
      <Password words={['Password to open', 'Passwort zum Öffnen']} value={open} onChange={setOpen} />
      <Password words={['Once more', 'Noch einmal']} value={again} onChange={setAgain} />
      <label className="check">
        <input type="checkbox" checked={limits} onChange={(event) => setLimits(event.currentTarget.checked)} />
        {say(['Limit what others may do', 'Einschränken, was andere dürfen'])}
      </label>
      {limits ? (
        <>
          <Password words={['Password for changes', 'Passwort für Änderungen']} value={change} onChange={setChange} />
          <label>
            <span>{say(['Allowed without it', 'Ohne dieses erlaubt'])}</span>
            <select value={allow} onChange={(event) => setAllow(event.currentTarget.value)}>
              {ALLOW.map(({ value, words }) => (
                <option key={value} value={value}>
                  {say(words)}
                </option>
              ))}
            </select>
          </label>
          <label className="check">
            <input type="checkbox" checked={print} onChange={(event) => setPrint(event.currentTarget.checked)} />
            {say(['Printing', 'Drucken'])}
          </label>
          <label className="check">
            <input type="checkbox" checked={copy} onChange={(event) => setCopy(event.currentTarget.checked)} />
            {say(['Copying text', 'Text kopieren'])}
          </label>
        </>
      ) : null}
      {wrong ? <p role="alert">{say(wrong)}</p> : null}
      <p className="soft">{say(['Nobody can open the file without the password, not even we. Keep it safe.', 'Ohne das Passwort kann niemand die Datei öffnen, auch wir nicht. Bewahre es gut auf.'])}</p>
      <p className="soft">
        {say([
          'Earlier versions of this file stay in Files. Everyone who may see the file can open them without the password. To share only the protected file, share a copy of it.',
          'Frühere Versionen dieser Datei bleiben in Dateien. Wer die Datei sehen darf, kann sie ohne Passwort öffnen. Um nur die geschützte Datei zu teilen, teile eine Kopie davon.',
        ])}
      </p>
      <button type="submit" className="filled" disabled={!may}>
        {say(['Protect', 'Schützen'])}
      </button>
    </Form>
  )
}

export function ProtectPanel() {
  const { session } = useHost()
  const say = useWords()
  const held = useSession(({ view }) => view.state?.protected)
  const waiting = useSession(({ editing }) => session.guarded && editing !== 'yes')
  return (
    <PanelFrame words={['Protect', 'Schützen']}>
      {waiting ? <p role="status">{say(['Getting the tools ready', 'Die Werkzeuge werden vorbereitet'])}</p> : held ? <Protected owner={held.owner} /> : <Protecting />}
    </PanelFrame>
  )
}
