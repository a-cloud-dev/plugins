import { Eraser, MoreHorizontal, Plus } from 'lucide-react'
import { useRef, useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import { Popup } from '../../ui/Popup.tsx'
import { lookOf } from '../looks.ts'
import type { Model, Style } from '../model.ts'
import { styleWords } from '../styleNames.ts'
import { sorted } from '../Styles.tsx'

const MOST = 20
const LINKED = / Char$|^Default Paragraph Font$/

type Choice = { id: string; words: Words; params?: Record<string, unknown> }

function choicesFor({ id, quick, builtin }: Style): Choice[] {
  return [
    { id: 'ui.changeStyle', words: ['Change …', 'Ändern …'], params: { style: id } },
    { id: 'styles.updateToMatch', words: ['Update to match the selection', 'An die Auswahl anpassen'], params: { style: id } },
    { id: 'styles.addToGallery', words: quick ? ['Remove from the gallery', 'Aus dem Katalog entfernen'] : ['Add to the gallery', 'In den Katalog aufnehmen'], params: { style: id, value: !quick } },
    ...(builtin ? [] : [{ id: 'styles.delete', words: ['Delete', 'Löschen'] as Words, params: { style: id } }]),
  ]
}

function More({ model, style }: { model: Model; style: Style }) {
  const say = useWords()
  const anchor = useRef<HTMLButtonElement>(null)
  const [open, setOpen] = useState(false)
  const label = say([`More for ${style.name}`, `Mehr zu ${styleWords(style.name)[1]}`])
  return (
    <>
      <button ref={anchor} type="button" className="ac-icon-button" aria-haspopup="menu" aria-expanded={open} aria-label={label} title={label} onClick={() => setOpen(!open)}>
        <MoreHorizontal size={16} aria-hidden />
      </button>
      {open ? (
        <Popup anchor={anchor} label={label} onClose={() => setOpen(false)}>
          {choicesFor(style).map((choice) => (
            <button key={choice.id} type="button" role="menuitem" className="entry" onClick={() => (setOpen(false), model.run(choice))}>
              {say(choice.words)}
            </button>
          ))}
        </Popup>
      ) : null}
    </>
  )
}

export function StylePane({ model, dark, onClose }: { model: Model; dark: boolean; onClose: () => void }) {
  const say = useWords()
  const [all, setAll] = useState(false)
  const quick = sorted(model.styles)
  const rest = model.styles.filter((style) => style.kind !== 'table' && !LINKED.test(style.name) && !quick.includes(style)).sort((one, other) => say(styleWords(one.name)).localeCompare(say(styleWords(other.name))))
  return (
    <Pane words={['Styles', 'Formatvorlagen']} onClose={onClose}>
      <button type="button" className="entry" onClick={() => model.run({ id: 'format.clear', words: ['Clear all formatting', 'Alle Formatierungen löschen'] })}>
        <Eraser size={16} aria-hidden />
        <span>{say(['Clear all formatting', 'Alle Formatierungen löschen'])}</span>
      </button>
      <ul className="choices styles">
        {[...quick, ...(all ? rest : [])].map((style) => (
          <li key={style.id}>
            <button type="button" className="entry" aria-pressed={model.state.look.styleName === style.name} onClick={() => model.run({ id: 'styles.apply', params: { style: style.id }, words: styleWords(style.name) })}>
              <span style={lookOf(style, dark, MOST)}>{say(styleWords(style.name))}</span>
              <small aria-hidden>{style.kind === 'paragraph' ? '¶' : 'a'}</small>
            </button>
            <More model={model} style={style} />
          </li>
        ))}
      </ul>
      <label className="check">
        <input type="checkbox" className="ac-checkbox" checked={all} onChange={(event) => setAll(event.currentTarget.checked)} />
        <span>{say(['Show all styles', 'Alle Formatvorlagen anzeigen'])}</span>
      </label>
      <button type="button" className="ac-button" onClick={() => model.run({ id: 'ui.newStyle', words: ['New style', 'Neue Formatvorlage'] })}>
        <Plus size={16} aria-hidden />
        {say(['New style …', 'Neue Formatvorlage …'])}
      </button>
    </Pane>
  )
}
