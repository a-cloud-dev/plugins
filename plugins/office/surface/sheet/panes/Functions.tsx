import { useEffect, useMemo, useRef, useState } from 'react'
import { useWords } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Known, Model } from '../model.ts'
import { categoryWords } from '../tabs/formulas.tsx'
import { Form } from '../../ui/Form.tsx'

const MOST = 300

export function Functions({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const field = useRef<HTMLInputElement>(null)
  const [wanted, setWanted] = useState('')
  const [category, setCategory] = useState('')
  const [chosen, setChosen] = useState<Known | null>(null)
  const { functions } = model
  useEffect(() => field.current?.focus(), [])
  const categories = useMemo(() => [...new Set(functions.map((item) => item.category))], [functions])
  const listed = useMemo(() => {
    const text = wanted.trim().toLowerCase()
    const inside = functions.filter((item) => (!category || item.category === category) && (!text || [item.name, item.english ?? '', item.description].some((part) => part.toLowerCase().includes(text))))
    return text ? inside.toSorted((one, two) => Number(two.name.toLowerCase().startsWith(text)) - Number(one.name.toLowerCase().startsWith(text))) : inside
  }, [functions, category, wanted])
  const insert = ({ name }: Known) => model.run({ id: 'ui.startFunction', params: { name }, words: ['Insert', 'Einfügen'] })
  return (
    <Pane words={['Insert function', 'Funktion einfügen']} onClose={onClose}>
      <Form
        onSend={() => {
          const first = chosen ?? listed[0]
          if (first) insert(first)
        }}
      >
        <label>
          <span>{say(['Search', 'Suchen'])}</span>
          <input ref={field} type="search" className="ac-field" value={wanted} onChange={(event) => (setWanted(event.currentTarget.value), setChosen(null))} />
        </label>
        <label>
          <span>{say(['Category', 'Kategorie'])}</span>
          <select className="ac-field" value={category} onChange={(event) => setCategory(event.currentTarget.value)}>
            <option value="">{say(['All', 'Alle'])}</option>
            {categories.map((key) => (
              <option key={key} value={key}>
                {say(categoryWords(key))}
              </option>
            ))}
          </select>
        </label>
        {chosen ? (
          <div className="known">
            <code>{chosen.signature}</code>
            <p lang="en">{chosen.description}</p>
            <button type="submit" className="ac-button">{say(['Insert', 'Einfügen'])}</button>
          </div>
        ) : null}
      </Form>
      <ul className="choices">
        {listed.slice(0, MOST).map((item) => (
          <li key={item.name}>
            <button type="button" className="entry" aria-pressed={chosen?.name === item.name} onClick={() => setChosen(item)} onDoubleClick={() => insert(item)}>
              <span>{item.name}</span>
            </button>
          </li>
        ))}
      </ul>
    </Pane>
  )
}
