import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties } from 'react'
import { useWords } from '../../core/words.ts'
import { useDraft } from '../draft.ts'
import { isRefusedValue, refusalOf, typed } from '../formats.ts'
import { useFrame, useHost, useMay, useSession } from '../host.ts'
import type { Field, FieldPlace, Order, Tool } from '../model.ts'
import { placedStyle } from '../Sheet.tsx'
import { isSignedOver, signIn } from '../signing.ts'

type Props = { field: Field; place: FieldPlace; style: CSSProperties; scale: number }

const shownOf = (field: Field): string => {
  const own = typed(field)
  return field.options.find(({ value }) => value === own)?.name ?? own
}

function useWriting(field: Field) {
  const { session, frame } = useHost()
  const say = useWords()
  const kept = shownOf(field)
  const [writing, setWriting] = useState(false)
  const box = useRef<HTMLInputElement & HTMLTextAreaElement>(null)
  const keptNow = (fields: readonly Field[]) => shownOf(fields.find(({ name }) => name === field.name) ?? field)
  const held = useDraft(
    kept,
    async (words, isTyping) => {
      let cause: string | null = null
      const order: Order = field.kind === 'choice' ? { on: 'form', do: 'choose', name: field.name, values: [exportOf(field, words)] } : { on: 'form', do: 'write', name: field.name, text: words }
      const acted = await session.act(order, undefined, (refused) => (cause = refused))
      if (acted) return keptNow(acted.view.fields)
      const isValue = isRefusedValue(cause)
      if (isTyping && isValue) return false
      begin(kept)
      if (isValue) frame.set({ told: say(refusalOf(field, words, cause ?? '')) })
      else if (cause) session.refuse(cause)
      return true
    },
    true,
  )
  const { draft, text, begin, write } = held
  useEffect(() => void (draft.takes(kept, document.activeElement === box.current) && begin(kept)), [begin, draft, kept])
  useLayoutEffect(() => void (writing && field.reads !== null && box.current?.select()), [writing])
  const leave = async () => {
    await new Promise((resolve) => setTimeout(resolve))
    await draft.keep(!document.hasFocus())
    if (draft.changed || document.activeElement === box.current) return
    setWriting(false)
    if (draft.takes(kept, false)) begin(keptNow(session.store.get().view.fields))
  }
  return {
    ref: box,
    value: (writing && !field.readOnly) || text !== kept ? text : (field.reads ?? text),
    write,
    onFocus: () => setWriting(!field.readOnly),
    onBlur: () => void leave(),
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
  const isDone = useSession(({ view }) => isSignedOver(view.comments, place.page, place.box))
  if (isDone || Math.min(place.box[2], place.box[3]) < LEAST) return null
  if (field.signed) return <button type="button" className="signed-here" style={style} aria-label={`${field.hint ?? field.name}: ${say(['signed, details', 'signiert, Einzelheiten'])}`} onClick={() => host.frame.set({ dialog: 'about' })} />
  return (
    <button type="button" className="sign-here" style={style} aria-label={field.hint ?? field.name} onClick={() => void signIn(host, { page: place.page, box: place.box })}>
      {say(['Sign here', 'Hier unterschreiben'])}
    </button>
  )
}

const Menu = (props: Props) => (props.field.editable ? <TextField {...props} /> : <Choice {...props} />)

const SHOWN = { text: TextField, choice: Menu, list: Choice, check: Tick, radio: Tick, signature: SignField, button: null }

const ON_WHITE = { colorScheme: 'light' }
const USED: ReadonlySet<Tool> = new Set<Tool>(['select', 'hand'])
const SHOWN_WITH: ReadonlySet<Tool> = new Set<Tool>([...USED, 'sign', 'type', 'check', 'cross', 'dot'])

export function Fields({ page, scale }: { page: number; scale: number }) {
  const fields = useSession((state) => state.view.fields)
  const tool = useFrame((frame) => frame.tool)
  const panel = useFrame((frame) => frame.panel)
  const may = useMay('fill')
  if (!may || panel === 'form' || !SHOWN_WITH.has(tool)) return null
  return (
    <div className="fields" style={ON_WHITE} inert={!USED.has(tool)}>
      {fields.flatMap((field) => {
        const Shown = SHOWN[field.kind]
        return Shown ? field.places.filter((place) => place.page === page && !place.hidden).map((place) => <Shown key={`${field.name}.${place.place}`} field={field} place={place} scale={scale} style={placedStyle(place.box, scale)} />) : []
      })}
    </div>
  )
}
