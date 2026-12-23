import { ChevronDown } from 'lucide-react'
import { useRef, useState } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { Popup } from '../ui/Popup.tsx'
import type { Model, Style } from './model.ts'

const GERMAN: Record<string, string> = {
  Normal: 'Standard',
  'No Spacing': 'Kein Leerraum',
  Title: 'Titel',
  Subtitle: 'Untertitel',
  Quote: 'Zitat',
  'Intense Quote': 'Intensives Zitat',
  Emphasis: 'Hervorhebung',
  Strong: 'Fett',
  'List Paragraph': 'Listenabsatz',
  Caption: 'Beschriftung',
  'Subtle Emphasis': 'Schwache Hervorhebung',
  'Intense Emphasis': 'Intensive Hervorhebung',
  'Subtle Reference': 'Schwacher Verweis',
  'Intense Reference': 'Intensiver Verweis',
  'Book Title': 'Buchtitel',
}

export const styleWords = (name: string): Words => [name, GERMAN[name] ?? name.replace(/^Heading (\d)$/, 'Überschrift $1')]

const LOOKS: readonly (readonly [RegExp, string])[] = [
  [/^Heading 1$/, 'h1'],
  [/^Heading 2$/, 'h2'],
  [/^Heading \d$/, 'h3'],
  [/^Title$/, 'big'],
  [/Subtitle/, 'soft'],
  [/Quote|Emphasis/, 'slanted'],
  [/Strong|Book/, 'strong'],
]

const lookOf = (name: string): string => LOOKS.find(([pattern]) => pattern.test(name))?.[1] ?? ''

const ORDER = ['Normal', 'No Spacing', 'Heading 1', 'Heading 2', 'Heading 3', 'Title', 'Subtitle']

export function sorted(styles: readonly Style[]): Style[] {
  const rank = ({ name }: Style) => (ORDER.includes(name) ? ORDER.indexOf(name) : ORDER.length)
  return styles.filter(({ quick }) => quick).sort((one, other) => rank(one) - rank(other))
}

function Card({ style, model, onDone }: { style: Style; model: Model; onDone?: () => void }) {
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
      <b className={lookOf(style.name)} aria-hidden>
        AaBb
      </b>
      <span>{say(words)}</span>
    </button>
  )
}

export function Styles({ model }: { model: Model }) {
  const say = useWords()
  const anchor = useRef<HTMLButtonElement>(null)
  const [open, setOpen] = useState(false)
  const styles = sorted(model.styles)
  return (
    <div className="gallery">
      <div>
        {styles.map((style) => (
          <Card key={style.id} style={style} model={model} />
        ))}
      </div>
      <button ref={anchor} type="button" className="opener" aria-haspopup="menu" aria-expanded={open} aria-label={say(['All styles', 'Alle Formatvorlagen'])} onClick={() => setOpen(!open)}>
        <ChevronDown size={14} aria-hidden />
      </button>
      {open ? (
        <Popup anchor={anchor} label={say(['Styles', 'Formatvorlagen'])} onClose={() => setOpen(false)}>
          <div className="cards">
            {styles.map((style) => (
              <Card key={style.id} style={style} model={model} onDone={() => setOpen(false)} />
            ))}
          </div>
        </Popup>
      ) : null}
    </div>
  )
}
