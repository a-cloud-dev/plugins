import { Lock, LockOpen, X } from 'lucide-react'
import { useState, type SyntheticEvent } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { Folds, Picked, Section } from '../../ui/Fold.tsx'
import { Pane } from '../../ui/Pane.tsx'
import { Tick } from '../../ui/Tick.tsx'
import { useGuard, type Guard } from '../Free.tsx'
import type { Model } from '../model.ts'

const ALLOWED: readonly (readonly [mode: string, words: Words])[] = [
  ['readOnly', ['Only reading', 'Nur Lesen']],
  ['comments', ['Commenting', 'Kommentieren']],
  ['trackedChanges', ['Changes that are tracked', 'Nachverfolgte Änderungen']],
  ['forms', ['Filling in forms', 'Formulare ausfüllen']],
  ['none', ['Everything', 'Alles']],
]
const WITH_EXCEPTIONS = ['readOnly', 'comments']
const DIFFERENT: Words = ['The two passwords differ.', 'Die beiden Kennwörter sind verschieden.']

type Secret = { words: Words; value: string; isNew?: boolean; onChange: (text: string) => void }

function Password({ words, value, isNew, onChange }: Secret) {
  return (
    <label className="asked">
      <span>{useWords()(words)}</span>
      <input type="password" className="ac-field" autoComplete={isNew ? 'new-password' : 'off'} value={value} onChange={(event) => onChange(event.currentTarget.value)} onKeyDown={(event) => event.key !== 'Escape' && event.stopPropagation()} />
    </label>
  )
}

function useAsked(model: Model) {
  const say = useWords()
  const [wrong, setWrong] = useState<string | null>(null)
  const ask = async (params: Record<string, unknown>) => setWrong(await model.session.tried('review.restrict', params))
  return { wrong, refuse: (words: Words) => setWrong(say(words)), ask }
}

const kept = (event: SyntheticEvent) => event.preventDefault()

function Exceptions({ count, chosen, ask }: { count: number; chosen: boolean; ask: (params: Record<string, unknown>) => void }) {
  const say = useWords()
  return (
    <Section words={['Exceptions', 'Ausnahmen']}>
      <p>{say(count ? [count === 1 ? 'Everybody may edit one place.' : `Everybody may edit ${count} places.`, count === 1 ? 'Eine Stelle darf jeder bearbeiten.' : `${count} Stellen darf jeder bearbeiten.`] : ['Select text that everybody may still edit.', 'Markiere Text, den trotzdem jeder bearbeiten darf.'])}</p>
      <button type="button" className="ac-button" disabled={!chosen} onMouseDown={kept} onClick={() => ask({ exception: 'add' })}>
        {say(['Allow for the selection', 'Für die Auswahl erlauben'])}
      </button>
      {count ? (
        <button type="button" className="ac-button" onMouseDown={kept} onClick={() => ask({ exception: 'removeAll' })}>
          <X size={16} aria-hidden />
          {say(['Remove all exceptions', 'Alle Ausnahmen entfernen'])}
        </button>
      ) : null}
    </Section>
  )
}

function Open({ model, guard }: { model: Model; guard: Guard }) {
  const say = useWords()
  const { wrong, refuse, ask } = useAsked(model)
  const [mode, setMode] = useState('readOnly')
  const [formatting, setFormatting] = useState(false)
  const [password, setPassword] = useState('')
  const [again, setAgain] = useState('')
  const start = () => {
    setPassword('')
    setAgain('')
    if (password === again) void ask({ mode, formatting, ...(password ? { password } : {}) })
    else refuse(DIFFERENT)
  }
  return (
    <form onSubmit={(event) => (event.preventDefault(), start())}>
      <Folds aim={null}>
        <Section words={['What others may do', 'Was andere dürfen']}>
          <Picked long words={['Allowed is', 'Erlaubt ist']} value={mode} options={ALLOWED} onChoose={setMode} />
          <Tick words={['Format only with styles', 'Nur mit Formatvorlagen formatieren']} on={formatting} onChange={setFormatting} />
        </Section>
        {WITH_EXCEPTIONS.includes(mode) ? <Exceptions count={guard.exceptions} chosen={model.state.view.marked.length > 0} ask={(params) => void ask(params)} /> : null}
        <Section words={['Password', 'Kennwort']}>
          <Password isNew words={['Password (may stay empty)', 'Kennwort (kann leer bleiben)']} value={password} onChange={setPassword} />
          {password ? <Password isNew words={['Password once more', 'Kennwort wiederholen']} value={again} onChange={setAgain} /> : null}
        </Section>
      </Folds>
      {wrong ? <p role="alert">{wrong}</p> : null}
      <button type="submit" className="ac-button ac-filled" disabled={mode === 'none' && !formatting}>
        <Lock size={16} aria-hidden />
        {say(['Start protection', 'Schutz starten'])}
      </button>
      <p className="hint">{say(['This prevents changes by accident. Who may open the file is set under Share.', 'Das verhindert versehentliche Änderungen. Wer die Datei öffnen darf, legst du unter Teilen fest.'])}</p>
    </form>
  )
}

function Closed({ model, guard }: { model: Model; guard: Guard }) {
  const say = useWords()
  const { wrong, ask } = useAsked(model)
  const [password, setPassword] = useState('')
  const allowed = ALLOWED.find(([mode]) => mode === guard.protection)?.[1]
  return (
    <form onSubmit={(event) => (event.preventDefault(), setPassword(''), void ask({ stop: true, password }))}>
      <p>
        <strong>{say(['This document is protected.', 'Dieses Dokument ist geschützt.'])}</strong>
      </p>
      {allowed ? <p>{say([`Allowed is: ${allowed[0]}`, `Erlaubt ist: ${allowed[1]}`])}</p> : null}
      {guard.formatting ? <p>{say(['Text is formatted with styles only.', 'Text lässt sich nur mit Formatvorlagen formatieren.'])}</p> : null}
      {guard.exceptions ? <p>{say([`Places everybody may edit: ${guard.exceptions}`, `Stellen, die jeder bearbeiten darf: ${guard.exceptions}`])}</p> : null}
      {guard.password ? <Password words={['Password', 'Kennwort']} value={password} onChange={setPassword} /> : null}
      {wrong ? <p role="alert">{wrong}</p> : null}
      <button type="submit" className="ac-button" disabled={guard.password && !password}>
        <LockOpen size={16} aria-hidden />
        {say(['Stop protection', 'Schutz aufheben'])}
      </button>
    </form>
  )
}

export function Protect({ model, onClose }: { model: Model; onClose: () => void }) {
  const guard = useGuard(model)
  return (
    <Pane words={['Restrict editing', 'Bearbeitung einschränken']} onClose={onClose}>
      <div className="protect">{guard.protection ? <Closed model={model} guard={guard} /> : <Open model={model} guard={guard} />}</div>
    </Pane>
  )
}
