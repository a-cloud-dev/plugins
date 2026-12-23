import { useMemo, useState, type KeyboardEvent, type RefObject } from 'react'
import { useFollowed } from '../core/followed.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { Popup } from '../ui/Popup.tsx'
import type { Editing } from './editing.ts'
import { callAt, wordAt } from './formula.ts'
import type { Known } from './model.ts'

const MOST = 9

export function useSuggestions(editing: Editing, functions: readonly Known[], german: boolean) {
  const now = useStore(editing.store, (held) => held.now)
  const [closed, setClosed] = useState<string | null>(null)
  const typed = now && now.caret[0] === now.caret[1] && !now.point ? wordAt(now.text, now.caret[0]) : null
  const word = typed?.word.toUpperCase() ?? null
  const [at, setAt] = useFollowed(word, 0)
  const items = useMemo(() => (word ? functions.filter(({ name }) => name.startsWith(word)).slice(0, MOST) : []), [functions, word])
  const open = items.length > 0 && closed !== word
  const accept = (index = at) => {
    const item = items[index]
    if (item && typed) editing.put(`${item.name}(`, typed.from, typed.from + typed.word.length)
  }
  const press = (event: KeyboardEvent): boolean => {
    if (!open) return false
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') setAt((at + (event.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length)
    else if (event.key === 'Tab') accept()
    else if (event.key === 'Escape') setClosed(word)
    else return false
    return true
  }
  const call = now && !open ? callAt(now.text, now.caret[0], german) : null
  const known = call ? functions.find(({ name }) => name === call.name) : undefined
  return { open, items, at, accept, press, call, known }
}

export type Suggestions = ReturnType<typeof useSuggestions>

export function Suggest({ suggestions, anchor }: { suggestions: Suggestions; anchor: RefObject<HTMLElement | null> }) {
  const say = useWords()
  const { open, items, at, accept, call, known } = suggestions
  if (open) {
    return (
      <Popup key="list" anchor={anchor} label={say(['Functions', 'Funktionen'])} role="listbox" focus={false} onClose={() => undefined}>
        <div className="suggest">
          {items.map(({ name, signature, description }, index) => (
            <button key={name} type="button" role="option" aria-selected={index === at} className="entry" onPointerDown={(event) => event.preventDefault()} onClick={() => accept(index)}>
              <b>{name}</b>
              <small>{description || signature}</small>
            </button>
          ))}
        </div>
      </Popup>
    )
  }
  if (!call || !known) return null
  const inside = known.signature.slice(known.signature.indexOf('(') + 1, -1)
  const parts = inside.split(/[;,]\s*/)
  const current = Math.min(call.argument, parts.length - 1)
  return (
    <Popup key={known.name} anchor={anchor} label={say(['Arguments', 'Argumente'])} role="listbox" focus={false} onClose={() => undefined}>
      <p className="signature">
        {known.name}(
        {parts.map((part, index) => (
          <span key={index}>
            {index ? '; ' : ''}
            {index === current ? <b>{part}</b> : part}
          </span>
        ))}
        )
      </p>
    </Popup>
  )
}
