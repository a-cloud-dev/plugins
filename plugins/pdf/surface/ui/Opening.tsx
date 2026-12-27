import { CloudOff, FileWarning, KeyRound } from 'lucide-react'
import { useState } from 'react'
import { UNLOADED } from '../../../../kit/shared/surface/engine.ts'
import type { OpenFile } from '../core/file.ts'
import { useWords, type Words } from '../core/words.ts'
import { Logo } from './Logo.tsx'
import { Form } from './Form.tsx'

export type Step = 'loading' | 'reading' | 'password' | 'failed'

type Props = { file: OpenFile; step: Step; reason: string | null; onHome: () => void; onAgain: () => void; onPassword?: (password: string) => void }

const STEPS: Partial<Record<Step, Words>> = {
  loading: ['Getting everything ready…', 'Alles wird vorbereitet …'],
  reading: ['Opening the file…', 'Die Datei wird geöffnet …'],
}

function Password({ wrong, onPassword }: { wrong: boolean; onPassword: (password: string) => void }) {
  const say = useWords()
  const [password, setPassword] = useState('')
  return (
    <Form
      onSubmit={() => {
        onPassword(password)
      }}
    >
      <KeyRound size={28} strokeWidth={1.5} aria-hidden />
      <label>
        {say(['This file is protected. Enter its password.', 'Diese Datei ist geschützt. Gib ihr Passwort ein.'])}
        <input type="password" autoFocus value={password} aria-invalid={wrong} onChange={(event) => setPassword(event.currentTarget.value)} />
      </label>
      {wrong ? <p role="alert">{say(['That password is not right.', 'Das Passwort stimmt nicht.'])}</p> : null}
      <button type="submit" className="filled">
        {say(['Open', 'Öffnen'])}
      </button>
    </Form>
  )
}

function Unloaded({ onAgain }: { onAgain: () => void }) {
  const say = useWords()
  return (
    <div role="alert">
      <CloudOff size={28} strokeWidth={1.5} aria-hidden />
      <p>{say(['This file could not be loaded. Check your connection and try again.', 'Diese Datei ließ sich nicht laden. Prüfe deine Verbindung und versuche es noch einmal.'])}</p>
      <button type="button" className="filled" onClick={onAgain}>
        {say(['Try again', 'Noch einmal versuchen'])}
      </button>
    </div>
  )
}

export function Opening({ file, step, reason, onHome, onAgain, onPassword }: Props) {
  const say = useWords()
  const words = STEPS[step]
  return (
    <main className="opening" aria-busy={words !== undefined}>
      <Logo size={48} />
      <h1>{file.name}</h1>
      {words ? (
        <>
          <p role="status">{say(words)}</p>
          <progress />
        </>
      ) : null}
      {step === 'password' && onPassword ? <Password wrong={reason === 'wrong'} onPassword={onPassword} /> : null}
      {step === 'failed' && reason === UNLOADED ? <Unloaded onAgain={onAgain} /> : null}
      {step === 'failed' && reason !== UNLOADED ? (
        <div role="alert">
          <FileWarning size={28} strokeWidth={1.5} aria-hidden />
          <p>{say(['This file could not be opened. It may be damaged. It was not changed.', 'Diese Datei ließ sich nicht öffnen. Vielleicht ist sie beschädigt. Sie wurde nicht verändert.'])}</p>
          {reason ? <small>{reason}</small> : null}
          <button type="button" className="filled" onClick={onHome}>
            {say(['Back to all PDFs', 'Zurück zu allen PDFs'])}
          </button>
        </div>
      ) : null}
    </main>
  )
}
