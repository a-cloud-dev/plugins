import { useEffect, useId, useRef, useState, type KeyboardEvent, type ReactNode } from 'react'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import { suggested, withName, type Reader } from '../core/mentions.ts'
import { useAround } from './around.ts'

type Props = { value: string; label: Words; autoFocus: boolean; onChange: (value: string) => void }

export function Mentioning({ value, label, autoFocus, onChange }: Props): ReactNode {
  const { work } = useAround()
  const say = useWords()
  const id = useId()
  const field = useRef<HTMLTextAreaElement>(null)
  const caret = useRef<number | null>(null)
  const readers = useStore(work.readers.found)
  const [head, setHead] = useState<number | null>(null)
  const [at, setAt] = useState(0)
  const asked = head === null ? null : suggested(value, head, readers)
  const people = asked?.people ?? []
  useEffect(() => void (asked && work.readers.ask()), [asked !== null, work])
  useEffect(() => {
    if (caret.current === null) return
    field.current?.setSelectionRange(caret.current, caret.current)
    caret.current = null
  }, [value])
  const choose = (one: Reader) => {
    if (!asked || head === null) return
    const next = withName(value, asked.from, head, one.name)
    caret.current = next.caret
    setHead(null)
    onChange(next.value)
    field.current?.focus()
  }
  const press = (event: KeyboardEvent) => {
    const one = people[at]
    if (!one || event.ctrlKey || event.metaKey) return
    if (event.key === 'ArrowDown') setAt((at + 1) % people.length)
    else if (event.key === 'ArrowUp') setAt((at + people.length - 1) % people.length)
    else if (event.key === 'Enter' || event.key === 'Tab') choose(one)
    else if (event.key === 'Escape') setHead(null)
    else return
    event.preventDefault()
    event.stopPropagation()
  }
  return (
    <div className="mentioning">
      <textarea
        ref={field}
        className="ac-field"
        rows={2}
        value={value}
        autoFocus={autoFocus}
        placeholder={say(label)}
        aria-label={say(label)}
        role="combobox"
        aria-autocomplete="list"
        aria-expanded={people.length > 0}
        aria-controls={`${id}-list`}
        aria-activedescendant={people.length > 0 ? `${id}-${at}` : undefined}
        onKeyDown={press}
        onBlur={() => setHead(null)}
        onSelect={({ currentTarget }) => (setHead(currentTarget.selectionStart), setAt(0))}
        onChange={({ target }) => (setHead(target.selectionStart), setAt(0), onChange(target.value))}
      />
      {people.length > 0 ? (
        <ul id={`${id}-list`} className="names" role="listbox" aria-label={say(['People', 'Personen'])}>
          {people.map((one, place) => (
            <li key={one.id} id={`${id}-${place}`} role="option" aria-selected={place === at} onMouseDown={(event) => (event.preventDefault(), choose(one))}>{one.name}</li>
          ))}
        </ul>
      ) : null}
    </div>
  )
}
