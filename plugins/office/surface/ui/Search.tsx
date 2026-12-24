import { Search as Glass } from 'lucide-react'
import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react'
import { useWords } from '../core/words.ts'
import { useHost } from './Control.tsx'
import { commandsOf, search } from './found.ts'
import { Popup } from './Popup.tsx'
import type { Tab } from './ribbon.ts'

export function Search({ tabs, onDone }: { tabs: readonly Tab[]; onDone: () => void }) {
  const say = useWords()
  const host = useHost()
  const german = say(['en', 'de']) === 'de'
  const [open, setOpen] = useState(false)
  const [wanted, setWanted] = useState('')
  const [at, setAt] = useState(0)
  const field = useRef<HTMLInputElement>(null)
  const found = useMemo(() => (wanted ? search(commandsOf(tabs), wanted, german) : []), [tabs, wanted, german])
  useEffect(() => {
    const press = (event: globalThis.KeyboardEvent) => {
      if (!event.altKey || event.ctrlKey || event.code !== 'KeyQ') return
      event.preventDefault()
      setOpen(true)
    }
    addEventListener('keydown', press, true)
    return () => removeEventListener('keydown', press, true)
  }, [])
  useEffect(() => {
    if (open) field.current?.focus()
  }, [open])
  const leave = () => {
    setOpen(false)
    setWanted('')
    onDone()
  }
  const choose = (index: number) => {
    const command = found[index]
    if (!command || host.off(command.action.id)) return
    leave()
    host.run(command.action)
  }
  const press = (event: KeyboardEvent) => {
    const to = { ArrowDown: at + 1, ArrowUp: at - 1 }[event.key]
    if (event.key === 'Escape') leave()
    else if (event.key === 'Enter') choose(at)
    else if (to !== undefined && found.length > 0) setAt((to + found.length) % found.length)
    else return
    event.preventDefault()
  }
  if (!open) return null
  const label = say(['Search commands', 'Befehle suchen'])
  return (
    <label className="search">
      <Glass size={14} aria-hidden />
      <input
        ref={field}
        role="combobox"
        aria-expanded={wanted !== ''}
        aria-controls="commands"
        aria-activedescendant={found[at] ? `command-${at}` : undefined}
        aria-label={label}
        placeholder={label}
        value={wanted}
        onChange={(event) => (setWanted(event.target.value), setAt(0))}
        onKeyDown={press}
        onBlur={(event) => event.relatedTarget?.closest('#commands') || (setOpen(false), setWanted(''))}
      />
      {wanted ? (
        <Popup anchor={field} label={label} role="listbox" focus={false} onClose={() => setWanted('')}>
          <div id="commands">
            {found.map(({ action, place }, index) => (
              <button key={index} id={`command-${index}`} type="button" role="option" className="entry" tabIndex={-1} aria-selected={index === at} disabled={host.off(action.id)} onClick={() => choose(index)}>
                <i>{action.picture ?? (action.icon ? <action.icon size={16} strokeWidth={1.75} aria-hidden /> : null)}</i>
                <span>{say(action.words)}</span>
                <small>{say(place)}</small>
              </button>
            ))}
            {found.length === 0 ? <p className="soft">{say(['No command of this name', 'Kein Befehl mit diesem Namen'])}</p> : null}
          </div>
        </Popup>
      ) : null}
    </label>
  )
}
