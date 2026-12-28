import { useState, type ReactNode } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { ColourButton } from './Colours.tsx'
import { Dialog } from './Dialog.tsx'
import { fromShown, toRead, toShown, unitWords, type Unit } from './units.ts'

export type Value = string | number | boolean | null
export type Values = Record<string, Value>

export type Field = { key: string; words: Words; section?: Words } & (
  | { type: 'number'; unit: Unit; least?: number; most?: number; step?: number; empty?: boolean; fraction?: boolean }
  | { type: 'text'; long?: boolean; endless?: boolean; secret?: boolean; hint?: Words; suggestions?: readonly string[] }
  | { type: 'choice'; options: readonly (readonly [string, Words])[] }
  | { type: 'check' }
  | { type: 'fact' }
  | { type: 'colour'; none?: Words }
  | { type: 'own'; draw: (value: Value, onChange: (value: Value) => void) => ReactNode }
)

export type FormSpec = {
  words: Words
  fields: readonly Field[]
  start: Values
  submit?: Words
  note?: Words
  danger?: boolean
  done?: (values: Values, changed: ReadonlySet<string>) => Promise<string | null> | void
}

type FieldProps = { field: Field; value: Value; onChange: (value: Value) => void }

function NumberField({ field, value, onChange }: FieldProps & { field: Extract<Field, { type: 'number' }> }) {
  const say = useWords()
  const [text, setText] = useState(value === null ? '' : toShown(Number(value), field.unit))
  return (
    <span className="number">
      <input
        type="text"
        className="ac-field"
        inputMode="decimal"
        role="spinbutton"
        aria-valuenow={value === null ? undefined : Number(value)}
        aria-valuemin={field.least}
        aria-valuemax={field.most}
        value={text}
        onChange={(event) => {
          setText(event.currentTarget.value)
          const typed = fromShown(event.currentTarget.value, field.unit)
          if (typed !== null) onChange(Math.min(field.most ?? Infinity, Math.max(field.least ?? -Infinity, typed)))
          else if (field.empty) onChange(null)
        }}
        onKeyDown={(event) => {
          const by = { ArrowUp: 1, ArrowDown: -1 }[event.key]
          if (!by) return
          event.preventDefault()
          const shown = Number((fromShown(text, 'plain') ?? 0) + by * (field.step ?? 1))
          const next = Math.min(field.most ?? Infinity, Math.max(field.least ?? -Infinity, fromShown(String(shown), field.unit) ?? 0))
          setText(toShown(next, field.unit))
          onChange(next)
        }}
      />
      <span>{say(unitWords(field.unit))}</span>
    </span>
  )
}

function FieldInput({ field, value, onChange }: FieldProps) {
  const say = useWords()
  switch (field.type) {
    case 'number':
      return <NumberField field={field} value={value} onChange={onChange} />
    case 'fact':
      return <output>{toRead(value)}</output>
    case 'text':
      return field.long ? <textarea className="ac-field" rows={4} value={String(value ?? '')} onChange={(event) => onChange(event.currentTarget.value)} /> : <input className="ac-field" type={field.secret ? 'password' : 'text'} autoComplete={field.secret ? 'new-password' : undefined} value={String(value ?? '')} placeholder={field.hint && say(field.hint)} list={field.suggestions && `list-${field.key}`} onChange={(event) => onChange(event.currentTarget.value)} />
    case 'choice':
      return (
        <select className="ac-field" value={String(value ?? '')} onChange={(event) => onChange(event.currentTarget.value)}>
          {field.options.every(([key]) => key !== String(value ?? '')) ? <option value="" /> : null}
          {field.options.map(([key, words]) => (
            <option key={key} value={key}>
              {say(words)}
            </option>
          ))}
        </select>
      )
    case 'check':
      return <input type="checkbox" className="ac-checkbox" checked={value === true} onChange={(event) => onChange(event.currentTarget.checked)} />
    case 'own':
      return field.draw(value, onChange)
    case 'colour':
      return <ColourButton words={field.words} value={typeof value === 'string' ? value : null} none={field.none} onChange={onChange} />
  }
}

function Row({ field, children }: { field: Field; children: ReactNode }) {
  const say = useWords()
  if (field.type === 'own') return children
  return (
    <label>
      <span>{say(field.words)}</span>
      {children}
    </label>
  )
}

const WRITTEN = 'input:not([type=checkbox], [type=radio]), textarea'

const HALF = 24
const long = (field: Field, say: (words: Words) => string) => field.type === 'choice' && field.options.some(([, words]) => say(words).length > HALF)

export function FormDialog({ spec, onClose }: { spec: FormSpec; onClose: () => void }) {
  const say = useWords()
  const [values, setValues] = useState(spec.start)
  const [changed, setChanged] = useState<ReadonlySet<string>>(new Set())
  const [error, setError] = useState<string | null>(null)
  const submit = async () => {
    const reason = await spec.done?.(values, changed)
    if (reason) return setError(reason)
    if (reason !== '') return onClose()
    setError(say(['Something is still missing here.', 'Hier fehlt noch eine Angabe.']))
    const fields = [...(document.activeElement?.closest('dialog')?.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>(WRITTEN) ?? [])]
    fields.find((field) => !field.value.trim())?.focus()
  }
  return (
    <Dialog words={spec.words} submit={spec.submit} onClose={onClose} onSubmit={spec.done && (() => void submit())} error={error}>
      {spec.note ? <p className="note">{say(spec.note)}</p> : null}
      {spec.fields.map((field) => (
        <div key={field.key} className={`field ${field.type}${long(field, say) ? ' long' : ''}`}>
          {field.section ? <h3>{say(field.section)}</h3> : null}
          <Row field={field}>
            <FieldInput
              field={field}
              value={values[field.key] ?? null}
              onChange={(value) => {
                setValues((held) => ({ ...held, [field.key]: value }))
                setChanged((held) => new Set([...held, field.key]))
              }}
            />
          </Row>
          {field.type === 'text' && field.suggestions ? (
            <datalist id={`list-${field.key}`}>
              {field.suggestions.map((text) => (
                <option key={text} value={text} />
              ))}
            </datalist>
          ) : null}
        </div>
      ))}
    </Dialog>
  )
}
