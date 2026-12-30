import { useRef, useState } from 'react'
import { useNarrow } from '../core/narrow.ts'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import type { Form, Route } from '../model/thing.ts'
import type { Session } from '../tools/session.ts'
import { MARKERS, PENS, type Look, type Tool } from '../tools/style.ts'
import { NAMES, TEMPLATES, type Template } from '../tools/templates.ts'
import { SignButton } from './Button.tsx'
import { Popup } from './Popup.tsx'
import { Sign, type Mark } from './Sign.tsx'
import { Dots, Swatches } from './Swatches.tsx'

type One = { readonly tool: Tool; readonly words: Words; readonly sign: Mark; readonly keys: string }

const TOOLS: readonly One[] = [
  { tool: 'select', words: ['Select', 'Auswählen'], sign: 'pointer', keys: 'V' },
  { tool: 'hand', words: ['Move the board', 'Board verschieben'], sign: 'hand', keys: 'H' },
  { tool: 'note', words: ['Note', 'Notizzettel'], sign: 'note', keys: 'N' },
  { tool: 'text', words: ['Text', 'Text'], sign: 'text-box', keys: 'T' },
  { tool: 'shape', words: ['Shape', 'Form'], sign: 'shapes', keys: 'S' },
  { tool: 'line', words: ['Arrow', 'Pfeil'], sign: 'arrow', keys: 'L' },
  { tool: 'pen', words: ['Pen', 'Stift'], sign: 'pen', keys: 'P' },
  { tool: 'marker', words: ['Marker', 'Textmarker'], sign: 'highlighter', keys: 'M' },
  { tool: 'eraser', words: ['Eraser', 'Radierer'], sign: 'eraser', keys: 'E' },
  { tool: 'frame', words: ['Frame', 'Rahmen'], sign: 'frame', keys: 'F' },
  { tool: 'comment', words: ['Comment', 'Kommentar'], sign: 'comment', keys: 'C' },
]
const TO_LOOK: readonly Tool[] = ['select', 'hand', 'comment']
const ON_PHONE: readonly Tool[] = ['select', 'note', 'text', 'pen', 'shape', 'line']

export const FORM_WORDS: readonly { form: Form; words: Words }[] = [
  { form: 'rect', words: ['Rectangle', 'Rechteck'] },
  { form: 'round', words: ['Rounded rectangle', 'Abgerundetes Rechteck'] },
  { form: 'oval', words: ['Ellipse', 'Ellipse'] },
  { form: 'diamond', words: ['Diamond', 'Raute'] },
  { form: 'triangle', words: ['Triangle', 'Dreieck'] },
  { form: 'hexagon', words: ['Hexagon', 'Sechseck'] },
  { form: 'slant', words: ['Parallelogram', 'Parallelogramm'] },
  { form: 'star', words: ['Star', 'Stern'] },
]

export const ROUTE_WORDS: readonly { route: Route; words: Words; sign: Mark }[] = [
  { route: 'straight', words: ['Straight', 'Gerade'], sign: 'straight' },
  { route: 'curved', words: ['Curved', 'Gebogen'], sign: 'curved' },
  { route: 'elbow', words: ['With corners', 'Mit Ecken'], sign: 'elbow' },
]

function Choices({ tool, look, onLook }: { tool: Tool; look: Look; onLook: (look: Look) => void }) {
  if (tool === 'note') return <Swatches kind="note" words={['Colour', 'Farbe']} chosen={look.fill ?? null} onChoose={(fill) => onLook({ fill })} />
  if (tool === 'text') return <Swatches kind="ink" words={['Colour', 'Farbe']} chosen={look.ink ?? null} onChoose={(ink) => onLook({ ink })} />
  if (tool === 'pen' || tool === 'marker')
    return (
      <>
        <Dots sizes={tool === 'pen' ? PENS : MARKERS} words={['Width', 'Breite']} chosen={look.width ?? null} onChoose={(width) => onLook({ width })} />
        <Swatches kind={tool === 'pen' ? 'ink' : 'fill'} words={['Colour', 'Farbe']} chosen={look.stroke ?? null} onChoose={(stroke) => onLook({ stroke })} />
      </>
    )
  if (tool === 'shape')
    return (
      <div className="dots wrap">
        {FORM_WORDS.map(({ form, words }) => (
          <SignButton key={form} words={words} sign={form} pressed={look.form === form} onPress={() => onLook({ form })} />
        ))}
      </div>
    )
  if (tool === 'line')
    return (
      <div className="dots">
        {ROUTE_WORDS.map(({ route, words, sign }) => (
          <SignButton key={route} words={words} sign={sign} pressed={look.route === route} onPress={() => onLook({ route })} />
        ))}
        <SignButton words={['Arrow head', 'Pfeilspitze']} sign="arrow" pressed={look.head !== 'none'} onPress={() => onLook({ head: look.head === 'none' ? 'arrow' : 'none' })} />
      </div>
    )
  return null
}

const HAS_CHOICES: readonly Tool[] = ['note', 'text', 'pen', 'marker', 'shape', 'line']

type Pictures = { readonly template: (name: Template) => void; readonly files: () => void; readonly device: () => void }
type More = { rest: readonly One[]; pictures: Pictures | null; onCheer: (at: HTMLElement) => void; onPick: (tool: Tool) => void; onClose: () => void }

function Entry({ words, sign, onPress }: { words: Words; sign: Mark; onPress: (at: HTMLElement) => void }) {
  const say = useWords()
  return (
    <button type="button" role="menuitem" className="entry" onClick={({ currentTarget }) => onPress(currentTarget)}>
      <Sign name={sign} />
      {say(words)}
    </button>
  )
}

function Rest({ rest, pictures, onCheer, onPick, onClose }: More) {
  const say = useWords()
  const isNarrow = useNarrow()
  const then = (run: (at: HTMLElement) => void) => (at: HTMLElement): void => {
    run(at)
    onClose()
  }
  return (
    <>
      {rest.map(({ tool, words, sign }) => (
        <Entry key={tool} words={words} sign={sign} onPress={then(() => onPick(tool))} />
      ))}
      {isNarrow ? <Entry words={CHEER} sign="smile" onPress={then(onCheer)} /> : null}
      {pictures ? (
        <>
          <Entry words={['Picture from Files', 'Bild aus Dateien']} sign="picture" onPress={then(pictures.files)} />
          <Entry words={['Picture from this device', 'Bild von diesem Gerät']} sign="upload" onPress={then(pictures.device)} />
          <p className="heading">{say(['Templates', 'Vorlagen'])}</p>
          {TEMPLATES.map((name) => (
            <Entry key={name} words={NAMES[name]} sign="layout" onPress={then(() => pictures.template(name))} />
          ))}
        </>
      ) : null}
    </>
  )
}

const CHEER: Words = ['Send a reaction', 'Reaktion senden']

export function Tools({ session, pictures }: { session: Session; pictures: Pictures | null }) {
  const say = useWords()
  const isNarrow = useNarrow()
  const { editor } = session
  const tool = useStore(editor.store, (state) => state.tool)
  const isKept = useStore(editor.store, (state) => state.isKept)
  const look = useStore(editor.store, (state) => state.looks[state.tool])
  const hasChosen = useStore(editor.store, (state) => state.chosen.size > 0)
  const [isOpen, setOpen] = useState(false)
  const more = useRef<HTMLButtonElement>(null)
  const cheer = async (at: HTMLElement): Promise<void> => {
    const sign = await session.area.emoji({ at })
    if (sign !== null) session.cheer(sign)
  }
  const isStroke = (one: Tool): boolean => one === 'pen' || one === 'marker' || one === 'eraser'
  const pick = (one: Tool): void => editor.use(one, isStroke(one) || (one === tool && !isKept))
  const all = pictures ? TOOLS : TOOLS.filter((one) => TO_LOOK.includes(one.tool))
  const shown = isNarrow && pictures ? all.filter((one) => ON_PHONE.includes(one.tool)) : all
  const rest = all.filter((one) => !shown.includes(one))
  const words: Words = isNarrow ? ['More tools', 'Weitere Werkzeuge'] : ['Pictures and templates', 'Bilder und Vorlagen']
  return (
    <div className="tools" hidden={isNarrow && hasChosen}>
      <div className="tray" role="toolbar" aria-label={say(['Tools', 'Werkzeuge'])} aria-orientation={isNarrow ? 'horizontal' : 'vertical'}>
        {shown.map(({ tool: one, words: name, sign, keys }) => (
          <SignButton key={one} words={name} sign={sign} keys={keys} pressed={tool === one} onPress={() => pick(one)} className={tool === one && isKept && !isStroke(one) ? 'kept' : ''} />
        ))}
        {pictures ? <SignButton ref={more} words={words} sign="plus" expanded={isOpen} pressed={rest.some((one) => one.tool === tool)} onPress={() => setOpen(!isOpen)} /> : null}
        {isNarrow && pictures ? null : <SignButton words={CHEER} sign="smile" onPress={({ currentTarget }) => void cheer(currentTarget)} />}
      </div>
      {HAS_CHOICES.includes(tool) && !hasChosen ? (
        <div className="tray choices" key={tool}>
          <Choices tool={tool} look={look} onLook={(next) => editor.style(next)} />
        </div>
      ) : null}
      {isOpen ? (
        <Popup anchor={more} label={say(words)} onClose={() => setOpen(false)}>
          <Rest rest={rest} pictures={pictures} onCheer={(at) => void cheer(at)} onPick={pick} onClose={() => setOpen(false)} />
        </Popup>
      ) : null}
    </div>
  )
}
