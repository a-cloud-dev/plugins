import { ChevronDown } from 'lucide-react'
import { useRef, useState } from 'react'
import { useWords } from '../core/words.ts'
import { Popup } from '../ui/Popup.tsx'
import { lookOf } from './looks.ts'
import type { Model, Style } from './model.ts'
import { styleWords } from './styleNames.ts'

const MOST = 21

const ORDER = ['Normal', 'No Spacing', 'Heading 1', 'Heading 2', 'Heading 3', 'Title', 'Subtitle']

export function sorted(styles: readonly Style[]): Style[] {
  const rank = ({ name }: Style) => (ORDER.includes(name) ? ORDER.indexOf(name) : ORDER.length)
  return styles.filter(({ quick, kind }) => quick && kind !== 'table').sort((one, other) => rank(one) - rank(other))
}

function Card({ style, model, dark, onDone }: { style: Style; model: Model; dark: boolean; onDone?: () => void }) {
  const say = useWords()
  const words = styleWords(style.name)
  const on = model.state.look.styleName === style.name
  return (
    <button
      type="button"
      className="card"
      role={onDone ? 'menuitemradio' : undefined}
      aria-checked={onDone ? on : undefined}
      aria-pressed={onDone ? undefined : on}
      title={say(words)}
      onClick={() => {
        onDone?.()
        model.run({ id: 'styles.apply', params: { style: style.id }, words })
      }}
    >
      <b style={lookOf(style, dark, MOST)} aria-hidden>
        AaBb
      </b>
      <span>{say(words)}</span>
    </button>
  )
}

export function Styles({ model, dark }: { model: Model; dark: boolean }) {
  const say = useWords()
  const anchor = useRef<HTMLButtonElement>(null)
  const [open, setOpen] = useState(false)
  const styles = sorted(model.styles)
  return (
    <div className="gallery">
      <div>
        {styles.map((style) => (
          <Card key={style.id} style={style} model={model} dark={dark} />
        ))}
      </div>
      <button ref={anchor} type="button" className="opener" aria-haspopup="menu" aria-expanded={open} aria-label={say(['All styles', 'Alle Formatvorlagen'])} onClick={() => setOpen(!open)}>
        <ChevronDown size={14} aria-hidden />
      </button>
      {open ? (
        <Popup anchor={anchor} label={say(['Styles', 'Formatvorlagen'])} onClose={() => setOpen(false)}>
          <div className="cards">
            {styles.map((style) => (
              <Card key={style.id} style={style} model={model} dark={dark} onDone={() => setOpen(false)} />
            ))}
          </div>
        </Popup>
      ) : null}
    </div>
  )
}
