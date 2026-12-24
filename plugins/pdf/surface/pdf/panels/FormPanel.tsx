import { CalendarDays, ChevronDown, CircleDot, ListChecks, Signature, SquareCheck, TextCursorInput, type LucideIcon } from 'lucide-react'
import { useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { openPanel, takeTool, useFrame, useHost, useMay, useSession } from '../host.ts'
import type { Field, FieldKind } from '../model.ts'
import { PanelFrame } from './Panel.tsx'
import { Wants } from './Wants.tsx'

const KINDS: readonly { kind: FieldKind; words: Words; icon: LucideIcon }[] = [
  { kind: 'text', words: ['Text', 'Text'], icon: TextCursorInput },
  { kind: 'date', words: ['Date', 'Datum'], icon: CalendarDays },
  { kind: 'check', words: ['Tick box', 'Kästchen'], icon: SquareCheck },
  { kind: 'radio', words: ['One of several', 'Eines von mehreren'], icon: CircleDot },
  { kind: 'choice', words: ['Menu', 'Auswahlmenü'], icon: ChevronDown },
  { kind: 'list', words: ['List', 'Liste'], icon: ListChecks },
  { kind: 'signature', words: ['Signature', 'Unterschrift'], icon: Signature },
]

function Traits({ field }: { field: Field }) {
  const { session, frame } = useHost()
  const say = useWords()
  const [name, setName] = useState(field.name)
  const [hint, setHint] = useState(field.hint ?? '')
  const [options, setOptions] = useState(field.options.map((option) => option.name).join('\n'))
  const change = async (traits: Record<string, unknown>) => {
    const acted = await session.act({ on: 'form', do: 'change', name: field.name, traits })
    if (acted && typeof traits.name === 'string') frame.set({ field: traits.name })
  }
  const listed = field.kind === 'choice' || field.kind === 'list'
  const switches: readonly { key: string; on: boolean; words: Words }[] = [
    { key: 'needed', on: field.needed, words: ['Must be filled in', 'Muss ausgefüllt werden'] },
    { key: 'readOnly', on: field.readOnly, words: ['Cannot be changed', 'Nicht änderbar'] },
    ...(field.kind === 'text' ? [{ key: 'manyLines', on: field.manyLines, words: ['Several lines', 'Mehrere Zeilen'] } as const] : []),
    ...(field.kind === 'list' ? [{ key: 'several', on: field.several, words: ['Several choices', 'Mehrere Antworten'] } as const] : []),
  ]
  const lines = options.split('\n').map((line) => line.trim()).filter(Boolean)
  return (
    <div className="format" role="group" aria-label={say(['Chosen field', 'Gewähltes Feld'])} onKeyDown={({ key, target }) => key === 'Enter' && target instanceof HTMLInputElement && target.blur()}>
      <h3>{say(['Chosen field', 'Gewähltes Feld'])}</h3>
      <label>
        <span>{say(['Name', 'Name'])}</span>
        <input value={name} onChange={(event) => setName(event.currentTarget.value)} onBlur={() => name.trim() && name !== field.name && void change({ name: name.trim() })} />
      </label>
      <label>
        <span>{say(['Hint for the person filling in', 'Hinweis beim Ausfüllen'])}</span>
        <input value={hint} onChange={(event) => setHint(event.currentTarget.value)} onBlur={() => hint !== (field.hint ?? '') && void change({ hint })} />
      </label>
      {listed ? (
        <label>
          <span>{say(['Choices, one in each line', 'Auswahl, eine je Zeile'])}</span>
          <textarea rows={4} value={options} onChange={(event) => setOptions(event.currentTarget.value)} onBlur={() => lines.length > 0 && lines.join('\n') !== field.options.map((option) => option.name).join('\n') && void change({ options: lines })} />
        </label>
      ) : null}
      {field.kind === 'text' && !field.manyLines ? <Wants field={field} change={change} /> : null}
      {switches.map(({ key, on, words }) => (
        <label key={key} className="check">
          <input type="checkbox" checked={on} onChange={(event) => void change({ [key]: event.currentTarget.checked })} />
          {say(words)}
        </label>
      ))}
    </div>
  )
}

export function FormPanel() {
  const host = useHost()
  const say = useWords()
  const may = useMay('change')
  const { kind, tool, field } = useFrame((frame) => frame)
  const fields = useSession((state) => state.view.fields)
  const [told, setTold] = useState<number | null>(null)
  const [busy, setBusy] = useState(false)
  const chosen = fields.find(({ name }) => name === field)
  const detect = async () => {
    setBusy(true)
    const acted = await host.session.prepare()
    setBusy(false)
    if (acted) setTold(acted.view.fields.length - fields.length)
  }
  return (
    <PanelFrame words={['Prepare a form', 'Formular vorbereiten']}>
      <div className="choices">
        <button type="button" className="filled" disabled={!may || busy} onClick={() => void detect()}>
          {busy ? say(['Looking for fields…', 'Felder werden gesucht …']) : say(['Find fields by itself', 'Felder von selbst finden'])}
        </button>
      </div>
      {told === null ? null : <p role="status">{say([`${told} new fields.`, `${told} neue Felder.`])}</p>}
      <div className="tool-list" role="group" aria-label={say(['Add a field', 'Feld hinzufügen'])}>
        <h3>{say(['Add a field', 'Feld hinzufügen'])}</h3>
        {KINDS.map(({ kind: own, words, icon: Icon }) => (
          <button
            key={own}
            type="button"
            disabled={!may}
            aria-pressed={tool === 'field' && kind === own}
            onClick={() => {
              takeTool(host, 'field')
              host.frame.set({ kind: own, field: null })
            }}
          >
            <Icon size={18} strokeWidth={1.75} aria-hidden />
            {say(words)}
          </button>
        ))}
      </div>
      {tool === 'field' ? <p className="soft">{say(['Click on the page, or draw the field in the size you want.', 'Klicke auf die Seite, oder zieh das Feld in der Größe auf, die du willst.'])}</p> : null}
      {chosen ? <Traits key={chosen.name} field={chosen} /> : null}
      {fields.length > 0 ? (
        <div className="choices">
          <button type="button" onClick={() => openPanel(host, 'sign')}>
            {say(['Try filling it in', 'Ausfüllen ausprobieren'])}
          </button>
        </div>
      ) : null}
    </PanelFrame>
  )
}
