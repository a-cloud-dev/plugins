import { Check, ChevronDown, ChevronUp, X } from 'lucide-react'
import { useEffect, useRef, useState, type KeyboardEvent } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { Combo } from '../ui/Combo.tsx'
import type { Model } from './model.ts'
import { areaName } from './names.ts'
import { Typed } from './Typed.tsx'

function NameBox({ model }: { model: Model }) {
  const { session, state } = model
  const [names, setNames] = useState<readonly string[]>([])
  const { view } = state
  useEffect(() => void session.ask<{ names?: (string | { name: string })[] }>('edit.goTo', { list: true }).then((list) => setNames((list?.names ?? []).map((name) => (typeof name === 'string' ? name : name.name)))), [session, view.revision])
  const area = view.ranges[0]
  const named = area ? names.find((name) => name.toLowerCase() === areaName(area).toLowerCase()) : undefined
  const shown = named ?? view.cell.name
  const go = async (reference: string) => {
    model.focus()
    const refused = await session.tried('edit.goTo', { reference })
    if (refused && /^[\p{L}_][\p{L}\p{N}_.]*$/u.test(reference) && !model.readOnly) await session.run('formulas.defineName', { name: reference })
  }
  return <Combo words={['Name box', 'Namenfeld']} value={shown} width={104} options={names.map((name) => ({ value: name, label: name }))} free={(text) => text.length > 0} onChoose={(name) => void go(name)} />
}

export function FormulaBar({ model, onKey }: { model: Model; onKey: (event: KeyboardEvent) => void }) {
  const say = useWords()
  const { editing, state, dark, readOnly, frame, change } = model
  const now = useStore(editing.store, (held) => held.now)
  const field = useRef<HTMLTextAreaElement>(null)
  const drag = useRef<{ y: number; height: number } | null>(null)
  const small = (words: readonly [string, string], Icon: typeof X, press: () => void, off: boolean) => (
    <button type="button" className="control small" title={say(words)} aria-label={say(words)} disabled={off} onPointerDown={(event) => event.preventDefault()} onClick={press}>
      <Icon size={15} aria-hidden />
    </button>
  )
  const tall = frame.bar > 30
  return (
    <div className="formula-bar" style={{ height: frame.bar }}>
      <NameBox model={model} />
      <span className="deciding">
        {small(['Cancel', 'Abbrechen'], X, () => void editing.cancel(), !now)}
        {small(['Enter', 'Eingeben'], Check, () => void editing.commit('stay'), !now)}
        <button type="button" className="control small fx" title={say(['Insert function (Shift+F3)', 'Funktion einfügen (Umschalt+F3)'])} aria-label={say(['Insert function', 'Funktion einfügen'])} disabled={readOnly} onPointerDown={(event) => event.preventDefault()} onClick={() => model.run({ id: 'ui.functions', words: ['Insert function', 'Funktion einfügen'] })}>
          <span className="glyph" data-glyph="fx" aria-hidden />
        </button>
      </span>
      <Typed editing={editing} now={now} place="bar" field={field} shown={state.view.cell.text} label={say(['Formula bar', 'Bearbeitungsleiste'])} dark={dark} readOnly={readOnly} onKey={onKey} onFocus={() => (editing.now ? editing.place('bar') : editing.begin(null, 'edit', 'bar'))} />
      <button type="button" className="control small" aria-expanded={tall} title={tall ? say(['Fold the formula bar', 'Bearbeitungsleiste einklappen']) : say(['Open the formula bar', 'Bearbeitungsleiste ausklappen'])} aria-label={say(['Height of the formula bar', 'Höhe der Bearbeitungsleiste'])} onClick={() => change({ bar: tall ? 30 : 84 })}>
        {tall ? <ChevronUp size={14} aria-hidden /> : <ChevronDown size={14} aria-hidden />}
      </button>
      <i
        className="pull"
        onPointerDown={(event) => {
          event.currentTarget.setPointerCapture(event.pointerId)
          drag.current = { y: event.clientY, height: frame.bar }
        }}
        onPointerMove={(event) => drag.current && change({ bar: Math.min(320, Math.max(30, drag.current.height + event.clientY - drag.current.y)) })}
        onPointerUp={() => (drag.current = null)}
      />
    </div>
  )
}
