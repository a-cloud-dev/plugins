import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties } from 'react'
import { useWords } from '../../core/words.ts'
import { useDraft } from '../draft.ts'
import { isRefusedValue, refusalOf, typed } from '../formats.ts'
import { useFrame, useHost, useMay, useSession } from '../host.ts'
import type { Field, FieldPlace } from '../model.ts'
import { placedStyle } from '../Sheet.tsx'

type Props = { field: Field; place: FieldPlace; style: CSSProperties; scale: number }

function useWriting(field: Field) {
  const { session, frame } = useHost()
  const say = useWords()
  const own = typed(field)
  const kept = field.options.find(({ value }) => value === own)?.name ?? own
  const [writing, setWriting] = useState(false)
  const box = useRef<HTMLInputElement & HTMLTextAreaElement>(null)
  const draft = useDraft(kept, async (words) => {
    const acted = await (field.kind === 'choice' ? session.act({ on: 'form', do: 'choose', name: field.name, values: [exportOf(field, words)] }) : session.act({ on: 'form', do: 'write', name: field.name, text: words }))
    const { refused } = session.store.get()
    if (acted) return
    draft.begin(kept)
    if (refused === null || !isRefusedValue(refused)) return
    session.store.set({ refused: null })
    frame.set({ told: say(refusalOf(field, words, refused)) })
  })
  const { begin } = draft
  useEffect(() => begin(kept), [begin, kept])
  useLayoutEffect(() => void (writing && field.reads !== null && box.current?.select()), [writing, field.reads])
  return {
    ref: box,
    value: (writing && !field.readOnly) || draft.text !== kept ? draft.text : (field.reads ?? draft.text),
    write: draft.write,
    onFocus: () => setWriting(!field.readOnly),
    onBlur: () => (setWriting(false), draft.finish()),
  }
}

const exportOf = (field: Field, words: string): string => field.options.find(({ name }) => name === words)?.value ?? words

function TextField({ field, place, style, scale }: Props) {
  const { write, ref, ...writing } = useWriting(field)
  const size = field.manyLines ? 11 * scale : Math.min(14, place.box[3] * 0.62) * scale
  const listed = field.kind === 'choice' ? `${field.name}.${place.place}` : undefined
  const shared = {
    ...writing,
    'aria-label': field.hint ?? field.name,
    'aria-required': field.needed,
    title: field.hint ?? undefined,
    style: { ...style, fontSize: size, color: field.color ?? undefined },
    readOnly: field.readOnly,
    maxLength: field.most ?? undefined,
  }
  if (field.manyLines) return <textarea ref={ref} {...shared} onChange={(event) => write(event.currentTarget.value)} />
  return (
    <>
      <input ref={ref} {...shared} list={listed} type={field.secret ? 'password' : 'text'} onChange={(event) => write(event.currentTarget.value)} onKeyDown={(event) => event.key === 'Enter' && event.currentTarget.blur()} />
      {listed ? (
        <datalist id={listed}>
          {field.options.map(({ value, name }) => (
            <option key={value} value={name} />
          ))}
        </datalist>
      ) : null}
    </>
  )
}

function Choice({ field, style, scale, place }: Props) {
  const { session } = useHost()
  const [first = ''] = field.value
  return (
    <select
      aria-label={field.hint ?? field.name}
      title={field.hint ?? undefined}
      multiple={field.several}
      size={field.kind === 'list' ? Math.max(2, field.options.length) : undefined}
      disabled={field.readOnly}
      style={{ ...style, fontSize: Math.min(12, place.box[3] * 0.6) * scale }}
      value={field.several ? field.value : first}
      onChange={(event) => void session.act({ on: 'form', do: 'choose', name: field.name, values: [...event.currentTarget.selectedOptions].map((option) => option.value) })}
    >
      {field.kind === 'choice' && !field.options.some(({ value }) => value === first) ? <option value={first}>{first}</option> : null}
      {field.options.map(({ value, name }) => (
        <option key={value} value={value}>
          {name}
        </option>
      ))}
    </select>
  )
}

function Tick({ field, place, style }: Props) {
  const { session } = useHost()
  const change = (to: boolean) => void session.act(field.kind === 'radio' ? { on: 'form', do: 'pick', name: field.name, place: place.place } : { on: 'form', do: 'tick', name: field.name, to })
  return <input className="tick" type={field.kind === 'radio' ? 'radio' : 'checkbox'} name={field.name} aria-label={field.hint ?? `${field.name} ${place.on ?? ''}`} disabled={field.readOnly} style={style} checked={place.chosen} onChange={(event) => change(event.currentTarget.checked)} />
}

const LEAST = 4

function SignField({ field, place, style }: Props) {
  const host = useHost()
  const say = useWords()
  if (Math.min(place.box[2], place.box[3]) < LEAST) return null
  if (field.signed) return <button type="button" className="signed-here" style={style} aria-label={`${field.hint ?? field.name}: ${say(['signed, details', 'signiert, Einzelheiten'])}`} onClick={() => host.frame.set({ dialog: 'about' })} />
  return (
    <button type="button" className="sign-here" style={style} aria-label={field.hint ?? field.name} onClick={() => host.frame.set({ panel: 'sign', dialog: 'signature' })}>
      {say(['Sign here', 'Hier unterschreiben'])}
    </button>
  )
}

const Menu = (props: Props) => (props.field.editable ? <TextField {...props} /> : <Choice {...props} />)

const SHOWN = { text: TextField, choice: Menu, list: Choice, check: Tick, radio: Tick, signature: SignField, button: null }

export function Fields({ page, scale }: { page: number; scale: number }) {
  const fields = useSession((state) => state.view.fields)
  const tool = useFrame((frame) => frame.tool)
  const panel = useFrame((frame) => frame.panel)
  const may = useMay('fill')
  if (!may || panel === 'form' || (tool !== 'select' && tool !== 'hand')) return null
  return (
    <div className="fields">
      {fields.flatMap((field) => {
        const Shown = SHOWN[field.kind]
        return Shown ? field.places.filter((place) => place.page === page && !place.hidden).map((place) => <Shown key={`${field.name}.${place.place}`} field={field} place={place} scale={scale} style={placedStyle(place.box, scale)} />) : []
      })}
    </div>
  )
}
