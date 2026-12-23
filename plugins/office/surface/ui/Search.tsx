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
  const [wanted, setWanted] = useState('')
  const [at, setAt] = useState(0)
  const field = useRef<HTMLInputElement>(null)
  const found = useMemo(() => (wanted ? search(commandsOf(tabs), wanted, german) : []), [tabs, wanted, german])
  useEffect(() => {
    const open = (event: globalThis.KeyboardEvent) => {
      if (!event.altKey || event.ctrlKey || event.code !== 'KeyQ') return
      event.preventDefault()
      field.current?.focus()
    }
    addEventListener('keydown', open, true)
    return () => removeEventListener('keydown', open, true)
  }, [])
  const leave = () => {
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
        placeholder={`${label} (Alt+Q)`}
        value={wanted}
        onChange={(event) => (setWanted(event.target.value), setAt(0))}
        onKeyDown={press}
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
