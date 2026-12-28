import { ArrowDown, ArrowUp, Eye, EyeOff, Lock, LockOpen } from 'lucide-react'
import { useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Model, Thing } from '../model.ts'
import { thingWords } from '../names/things.ts'

function Row({ model, thing }: { model: Model; thing: Thing }) {
  const say = useWords()
  const [renaming, setRenaming] = useState(false)
  const { session, state, readOnly } = model
  const chosen = state.view.shapes.some(({ id }) => id === thing.id)
  const locked = state.view.shapes.find(({ id }) => id === thing.id)?.locked ?? thing.locked === true
  const name = say(thingWords(thing))
  const act = (words: Words, Icon: typeof Eye, run: () => void) => (
    <button type="button" className="ac-icon-button" title={say(words)} aria-label={`${say(words)}: ${name}`} disabled={readOnly} onClick={run}>
      <Icon size={14} aria-hidden />
    </button>
  )
  const rename = (next: string) => {
    setRenaming(false)
    if (next.trim() && next !== name) void session.run('shape.rename', { id: thing.id, name: next.trim() })
  }
  return (
    <li className={thing.hidden ? 'gone' : undefined}>
      {renaming ? (
        <input className="ac-field" autoFocus defaultValue={name} aria-label={say(['Name', 'Name'])} onBlur={(event) => rename(event.currentTarget.value)} onKeyDown={(event) => (event.stopPropagation(), event.key === 'Enter' ? event.currentTarget.blur() : event.key === 'Escape' && setRenaming(false))} />
      ) : (
        <button type="button" className="entry" aria-pressed={chosen} onClick={(event) => void session.run('edit.select', { ids: [thing.id], toggle: event.ctrlKey || event.metaKey })} onDoubleClick={() => readOnly || setRenaming(true)}>
          {name}
          {thing.text ? <small>{thing.text}</small> : null}
        </button>
      )}
      {act(locked ? ['Unlock', 'Entsperren'] : ['Lock', 'Sperren'], locked ? Lock : LockOpen, () => void session.run('shape.lock', { ids: [thing.id] }))}
      {act(thing.hidden ? ['Show', 'Einblenden'] : ['Hide', 'Ausblenden'], thing.hidden ? EyeOff : Eye, () => void session.run('shape.visible', { ids: [thing.id], visible: thing.hidden === true }))}
    </li>
  )
}

export function Selection({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { items, session, readOnly, state } = model
  const none = !state.view.shapes.length
  const all = (visible: boolean) => void session.run('shape.visible', { ids: items.map(({ id }) => id), visible })
  return (
    <Pane words={['Selection', 'Auswahl']} onClose={onClose}>
      {readOnly ? null : (
        <div className="line">
          <button type="button" className="ac-button" onClick={() => all(true)}>
            {say(['Show all', 'Alle anzeigen'])}
          </button>
          <button type="button" className="ac-button" onClick={() => all(false)}>
            {say(['Hide all', 'Alle ausblenden'])}
          </button>
          <button type="button" className="ac-icon-button" disabled={none} aria-label={say(['Bring forward', 'Nach vorne'])} onClick={() => void session.run('arrange.bringForward')}>
            <ArrowUp size={15} aria-hidden />
          </button>
          <button type="button" className="ac-icon-button" disabled={none} aria-label={say(['Send backward', 'Nach hinten'])} onClick={() => void session.run('arrange.sendBackward')}>
            <ArrowDown size={15} aria-hidden />
          </button>
        </div>
      )}
      {items.length ? (
        <ul className="things">
          {items.toReversed().map((thing) => (
            <Row key={thing.id} model={model} thing={thing} />
          ))}
        </ul>
      ) : (
        <p className="soft">{say(['This slide is empty.', 'Diese Folie ist leer.'])}</p>
      )}
    </Pane>
  )
}
