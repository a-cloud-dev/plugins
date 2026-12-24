import { use, useState } from 'react'
import { LocaleContext, useWords, type Words } from '../../core/words.ts'
import { formulaFrom, shownFormula } from '../formulas.ts'
import { useSession } from '../host.ts'
import type { Field, Rule, Way } from '../model.ts'

type Change = (traits: Record<string, unknown>) => Promise<void>
type Kind = 'anything' | 'number' | 'percent' | 'date' | 'time'

const KINDS: readonly { kind: Kind; words: Words }[] = [
  { kind: 'anything', words: ['Any text', 'Beliebiger Text'] },
  { kind: 'number', words: ['Number or amount', 'Zahl oder Betrag'] },
  { kind: 'percent', words: ['Per cent', 'Prozent'] },
  { kind: 'date', words: ['Date', 'Datum'] },
  { kind: 'time', words: ['Time', 'Uhrzeit'] },
]
const WAYS: readonly { way: Way; words: Words }[] = [
  { way: 'sum', words: ['Sum', 'Summe'] },
  { way: 'product', words: ['Product', 'Produkt'] },
  { way: 'average', words: ['Average', 'Durchschnitt'] },
  { way: 'least', words: ['Smallest', 'Kleinster Wert'] },
  { way: 'most', words: ['Largest', 'Größter Wert'] },
]

const kindOf = (rule: Rule | null): Kind | '' => {
  if (!rule || rule.kind === 'free') return 'anything'
  return rule.kind === 'mask' ? '' : rule.kind
}

function Written({ words, value, onDone }: { words: Words; value: string; onDone: (text: string) => void }) {
  const say = useWords()
  const [text, setText] = useState(value)
  const [held, setHeld] = useState(value)
  if (held !== value) {
    setHeld(value)
    setText(value)
  }
  return (
    <label>
      <span>{say(words)}</span>
      <input value={text} onChange={(event) => setText(event.currentTarget.value)} onBlur={() => text.trim() !== value && onDone(text.trim())} />
    </label>
  )
}

const numberIn = (text: string): number | null => {
  const read = Number(text.replace(',', '.'))
  return text === '' || Number.isNaN(read) ? null : read
}

function Numbers({ rule, change }: { rule: Rule; change: Change }) {
  const { decimals, unit, comma, ahead, least, most } = rule
  const put = (part: Partial<Rule>) => {
    const { decimals: places, unit: sign } = { ...rule, ...part }
    void change({ wants: rule.kind === 'percent' ? { as: 'percent', decimals: places, comma } : { as: 'number', decimals: places, comma, ahead, unit: sign } })
  }
  const shown = (limit: number | null) => (limit === null ? '' : comma ? String(limit).replace('.', ',') : String(limit))
  return (
    <div className="pairs">
      <Written words={['Decimal places', 'Nachkommastellen']} value={String(decimals)} onDone={(text) => put({ decimals: Math.min(6, Math.max(0, Math.round(numberIn(text) ?? 0))) })} />
      {rule.kind === 'number' ? <Written words={['Unit, such as €', 'Einheit, etwa €']} value={unit} onDone={(text) => put({ unit: text })} /> : null}
      <Written words={['At least', 'Mindestens']} value={shown(least)} onDone={(text) => void change({ limits: [numberIn(text), most] })} />
      <Written words={['At most', 'Höchstens']} value={shown(most)} onDone={(text) => void change({ limits: [least, numberIn(text)] })} />
    </div>
  )
}

function Working({ field, change }: { field: Field; change: Change }) {
  const say = useWords()
  const locale = use(LocaleContext)
  const fields = useSession((state) => state.view.fields)
  const others = fields.filter(({ kind, name, manyLines }) => (kind === 'text' || kind === 'choice') && !manyLines && name !== field.name)
  const names = others.map(({ name }) => name)
  const { works } = field
  const [writing, setWriting] = useState(works?.by === 'formula')
  const [picked, setPicked] = useState<{ way: Way | ''; of: string[] }>(works?.by === 'fields' ? works : { way: '', of: [] })
  const way = writing ? 'formula' : picked.way
  const { of } = picked
  const choose = (next: string) => {
    setWriting(next === 'formula')
    setPicked({ way: next === 'formula' ? '' : (next as Way | ''), of })
    if (next === '') void change({ works: { by: 'hand' }, readOnly: false })
    else if (next !== 'formula') void change({ works: { by: 'fields', way: next, of }, readOnly: true })
  }
  const tick = (name: string, on: boolean) => {
    const next = on ? [...of, name] : of.filter((own) => own !== name)
    setPicked({ ...picked, of: next })
    void change({ works: { by: 'fields', way, of: next } })
  }
  return (
    <>
      <label>
        <span>{say(['Worked out by itself', 'Rechnet sich selbst aus'])}</span>
        <select value={way} onChange={(event) => choose(event.currentTarget.value)}>
          <option value="">{say(['No, it is filled in', 'Nein, wird ausgefüllt'])}</option>
          {WAYS.map(({ way: own, words }) => (
            <option key={own} value={own}>
              {say(words)}
            </option>
          ))}
          <option value="formula">{say(['Formula of your own', 'Eigene Formel'])}</option>
        </select>
      </label>
      {way !== '' && way !== 'formula' ? (
        <fieldset>
          <legend>{say(['From these fields', 'Aus diesen Feldern'])}</legend>
          {names.map((name) => (
            <label key={name} className="check">
              <input type="checkbox" checked={of.includes(name)} onChange={(event) => tick(name, event.currentTarget.checked)} />
              {name}
            </label>
          ))}
          {names.length === 0 ? <p className="soft">{say(['There is no other field yet.', 'Es gibt noch kein anderes Feld.'])}</p> : null}
        </fieldset>
      ) : null}
      {writing ? (
        <Written
          words={['Formula, such as Price * Amount', 'Formel, etwa Preis * Menge']}
          value={works?.by === 'formula' ? shownFormula(works.text, locale.startsWith('de')) : ''}
          onDone={(text) => void change({ works: { by: 'formula', text: formulaFrom(text, names) }, readOnly: true })}
        />
      ) : null}
    </>
  )
}

export function Wants({ field, change }: { field: Field; change: Change }) {
  const say = useWords()
  const german = use(LocaleContext).startsWith('de')
  const { rule } = field
  const kind = kindOf(rule)
  const choose = (as: Kind) => {
    const wants = {
      anything: {},
      number: { decimals: 2, comma: german, unit: '', ahead: false },
      percent: { decimals: 0, comma: german },
      date: { pattern: german ? 'dd.mm.yyyy' : 'yyyy-mm-dd' },
      time: { pattern: 'HH:MM' },
    }[as]
    void change({ wants: { as, ...wants }, ...(as === 'number' || as === 'percent' ? {} : { limits: [null, null] }) })
  }
  return (
    <>
      <label>
        <span>{say(['What belongs in it', 'Was hineingehört'])}</span>
        <select value={kind} onChange={(event) => choose(event.currentTarget.value as Kind)}>
          {kind === '' ? <option value="">{rule?.pattern}</option> : null}
          {KINDS.map(({ kind: own, words }) => (
            <option key={own} value={own}>
              {say(words)}
            </option>
          ))}
        </select>
      </label>
      {rule && (kind === 'number' || kind === 'percent') ? <Numbers rule={rule} change={change} /> : null}
      {kind === 'number' || kind === 'percent' || field.works ? <Working field={field} change={change} /> : null}
    </>
  )
}
