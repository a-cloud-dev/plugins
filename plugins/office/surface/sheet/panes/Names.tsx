import { Pencil, Plus, Trash2 } from 'lucide-react'
import { useEffect, useState } from 'react'
import { useWords } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Name } from '../dialogs/formulas.ts'
import type { Model } from '../model.ts'

export function Names({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { session, state, readOnly } = model
  const [names, setNames] = useState<readonly Name[] | null>(null)
  const { revision } = state.view
  useEffect(() => void session.ask<Name[]>('formulas.nameManager').then((held) => setNames(held ?? [])), [session, revision])
  return (
    <Pane words={['Name manager', 'Namens-Manager']} onClose={onClose}>
      {readOnly ? null : (
        <button type="button" className="ac-button" onClick={() => model.run({ id: 'ui.defineName', words: ['New name', 'Neuer Name'] })}>
          <Plus size={15} aria-hidden /> {say(['New name', 'Neuer Name'])}
        </button>
      )}
      {names?.length === 0 ? <p className="soft">{say(['Give a range a name and use it in formulas.', 'Gib einem Bereich einen Namen und nutze ihn in Formeln.'])}</p> : null}
      <ul>
        {names?.map((held) => (
          <li key={`${held.scope}!${held.name}`} className="held">
            <button type="button" className="jump" onClick={() => (model.editing.now ? model.run({ id: 'ui.putName', params: { name: held.name }, words: ['Use', 'Verwenden'] }) : void session.run('edit.goTo', { reference: held.refersTo.replace(/^=/, '') }).then(model.focus))}>
              <b>{held.name}</b>
              <span>{held.refersTo}</span>
              {held.scope === 'Workbook' ? null : <span>{held.scope}</span>}
            </button>
            {readOnly ? null : (
              <>
                <button type="button" className="ac-icon-button" aria-label={say([`Edit ${held.name}`, `${held.name} bearbeiten`])} onClick={() => model.run({ id: 'ui.defineName', params: { held }, words: ['Edit name', 'Namen bearbeiten'] })}>
                  <Pencil size={15} aria-hidden />
                </button>
                <button type="button" className="ac-icon-button" aria-label={say([`Delete ${held.name}`, `${held.name} löschen`])} onClick={() => void session.run('formulas.deleteName', { name: held.name, scope: held.scope })}>
                  <Trash2 size={15} aria-hidden />
                </button>
              </>
            )}
          </li>
        ))}
      </ul>
    </Pane>
  )
}
