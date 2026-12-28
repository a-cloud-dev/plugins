import { CloudOff, FileWarning, KeyRound } from 'lucide-react'
import { useState } from 'react'
import type { OpenFile } from '../core/file.ts'
import { useWords, type Words } from '../core/words.ts'
import { Logo } from './Logo.tsx'
import { Form } from './Form.tsx'

export type Step = 'loading' | 'reading' | 'password' | 'failed' | 'unreached'

type Props = { file: OpenFile; assets: string; step: Step; reason: string | null; onHome: () => void; onAgain: () => void; onPassword?: (password: string) => void }

const STEPS: Partial<Record<Step, Words>> = {
  loading: ['Getting everything ready…', 'Alles wird vorbereitet …'],
  reading: ['Opening the file…', 'Die Datei wird geöffnet …'],
}

function Password({ wrong, onPassword }: { wrong: boolean; onPassword: (password: string) => void }) {
  const say = useWords()
  const [password, setPassword] = useState('')
  return (
    <Form
      onSend={() => {
        onPassword(password)
      }}
    >
      <KeyRound size={28} strokeWidth={1.5} aria-hidden />
      <label>
        {say(['This file is protected. Enter its password.', 'Diese Datei ist geschützt. Gib ihr Passwort ein.'])}
        <input type="password" className="ac-field" autoFocus value={password} aria-invalid={wrong} onChange={(event) => setPassword(event.currentTarget.value)} />
      </label>
      {wrong ? <p role="alert">{say(['That password is not right.', 'Das Passwort stimmt nicht.'])}</p> : null}
      <button type="submit" className="ac-button ac-filled">
        {say(['Open', 'Öffnen'])}
      </button>
    </Form>
  )
}

const LARGE = /has more than/

function Failed({ large, onHome }: { large: boolean; onHome: () => void }) {
  const say = useWords()
  return (
    <div role="alert">
      <FileWarning size={28} strokeWidth={1.5} aria-hidden />
      <p>
        {large
          ? say(['This file is too large to be opened here. It was not changed.', 'Diese Datei ist zu groß, um sie hier zu öffnen. Sie wurde nicht verändert.'])
          : say(['This file could not be opened. It may be damaged. It was not changed.', 'Diese Datei ließ sich nicht öffnen. Vielleicht ist sie beschädigt. Sie wurde nicht verändert.'])}
      </p>
      <button type="button" className="ac-button ac-filled" onClick={onHome}>
        {say(['Back to all files', 'Zurück zu allen Dateien'])}
      </button>
    </div>
  )
}

function Unreached({ onAgain, onHome }: { onAgain: () => void; onHome: () => void }) {
  const say = useWords()
  return (
    <div role="alert">
      <CloudOff size={28} strokeWidth={1.5} aria-hidden />
      <p>{say(['This file could not be loaded. Check your connection and try again.', 'Diese Datei konnte nicht geladen werden. Prüfe deine Verbindung und versuche es noch einmal.'])}</p>
      <button type="button" className="ac-button ac-filled" autoFocus onClick={onAgain}>
        {say(['Try again', 'Noch einmal versuchen'])}
      </button>
      <button type="button" className="link" onClick={onHome}>
        {say(['Back to all files', 'Zurück zu allen Dateien'])}
      </button>
    </div>
  )
}

export function Opening({ file, assets, step, reason, onHome, onAgain, onPassword }: Props) {
  const say = useWords()
  const words = STEPS[step]
  return (
    <main className="opening" aria-busy={words !== undefined}>
      <Logo kind={file.kind} assets={assets} />
      <h1>{file.name}</h1>
      {words ? (
        <>
          <p role="status">{say(words)}</p>
          <progress />
        </>
      ) : null}
      {step === 'password' && onPassword ? <Password wrong={reason === 'wrong'} onPassword={onPassword} /> : null}
      {step === 'failed' ? <Failed large={LARGE.test(reason ?? '')} onHome={onHome} /> : null}
      {step === 'unreached' ? <Unreached onAgain={onAgain} onHome={onHome} /> : null}
    </main>
  )
}
