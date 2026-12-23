import { FileWarning, KeyRound } from 'lucide-react'
import { useState } from 'react'
import type { OpenFile } from '../core/file.ts'
import { useWords, type Words } from '../core/words.ts'
import { Logo } from './Logo.tsx'
import { Form } from './Form.tsx'

export type Step = 'loading' | 'reading' | 'password' | 'failed'

type Props = { file: OpenFile; step: Step; reason: string | null; onHome: () => void; onPassword?: (password: string) => void }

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
        <input type="password" autoFocus value={password} aria-invalid={wrong} onChange={(event) => setPassword(event.currentTarget.value)} />
      </label>
      {wrong ? <p role="alert">{say(['That password is not right.', 'Das Passwort stimmt nicht.'])}</p> : null}
      <button type="button" data-send className="filled">
        {say(['Open', 'Öffnen'])}
      </button>
    </Form>
  )
}

export function Opening({ file, step, reason, onHome, onPassword }: Props) {
  const say = useWords()
  const words = STEPS[step]
  return (
    <main className="opening" aria-busy={words !== undefined}>
      <Logo kind={file.kind} />
      <h1>{file.name}</h1>
      {words ? (
        <>
          <p role="status">{say(words)}</p>
          <progress />
        </>
      ) : null}
      {step === 'password' && onPassword ? <Password wrong={reason === 'wrong'} onPassword={onPassword} /> : null}
      {step === 'failed' ? (
        <div role="alert">
          <FileWarning size={28} strokeWidth={1.5} aria-hidden />
          <p>{say(['This file could not be opened. It may be damaged. It was not changed.', 'Diese Datei ließ sich nicht öffnen. Vielleicht ist sie beschädigt. Sie wurde nicht verändert.'])}</p>
          {reason ? <small>{reason}</small> : null}
          <button type="button" className="filled" onClick={onHome}>
            {say(['Back to all files', 'Zurück zu allen Dateien'])}
          </button>
        </div>
      ) : null}
    </main>
  )
}
