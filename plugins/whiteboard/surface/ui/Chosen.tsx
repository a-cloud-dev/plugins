import { useRef, useState, type ReactNode, type RefObject } from 'react'
import { choose, type Choice } from '../core/menu.ts'
import { useNarrow } from '../core/narrow.ts'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import { rectToScreen } from '../draw/view.ts'
import { CLEAR, INK, type Thing } from '../model/thing.ts'
import { arranging, more, type Doing } from '../tools/menus.ts'
import type { Session } from '../tools/session.ts'
import { SIZES, WIDTHS, type Look } from '../tools/style.ts'
import { SignButton } from './Button.tsx'
import { Popup } from './Popup.tsx'
import type { Mark } from './Sign.tsx'
import { Dots, Swatches } from './Swatches.tsx'
import { FORM_WORDS, ROUTE_WORDS } from './Tools.tsx'

function same<Key extends keyof Thing>(things: readonly Thing[], key: Key): Thing[Key] | null {
  const [first] = things
  return first && things.every((thing) => thing[key] === first[key]) ? first[key] : null
}

function Opener({ words, sign, colour, children }: { words: Words; sign?: Mark; colour?: string | null; children: ReactNode }) {
  const say = useWords()
  const [isOpen, setOpen] = useState(false)
  const button = useRef<HTMLButtonElement>(null)
  return (
    <>
      {sign ? (
        <SignButton ref={button} words={words} sign={sign} expanded={isOpen} onPress={() => setOpen(!isOpen)} />
      ) : (
        <button ref={button} type="button" className="ac-icon-button ac-large" aria-label={say(words)} title={say(words)} aria-haspopup="true" aria-expanded={isOpen} onClick={() => setOpen(!isOpen)}>
          <i className={colour === CLEAR || !colour ? 'dab clear' : colour === INK ? 'dab ink' : 'dab'} style={colour && colour !== CLEAR && colour !== INK ? { background: colour } : undefined} />
        </button>
      )}
      {isOpen ? (
        <Popup anchor={button} label={say(words)} role="dialog" onClose={() => setOpen(false)}>
          <div className="panel">{children}</div>
        </Popup>
      ) : null}
    </>
  )
}

function Lines({ things, onLook }: { things: readonly Thing[]; onLook: (look: Look) => void }) {
  const say = useWords()
  const dashes: readonly { dash: Thing['dash']; words: Words }[] = [
    { dash: 'solid', words: ['Solid', 'Durchgezogen'] },
    { dash: 'dashed', words: ['Dashed', 'Gestrichelt'] },
    { dash: 'dotted', words: ['Dotted', 'Gepunktet'] },
  ]
  return (
    <>
      <Swatches kind="ink" words={['Line colour', 'Linienfarbe']} chosen={same(things, 'stroke')} onChoose={(stroke) => onLook({ stroke })} />
      <Dots sizes={WIDTHS} words={['Line width', 'Linienbreite']} chosen={same(things, 'width')} onChoose={(width) => onLook({ width })} />
      <div className="dots">
        {dashes.map(({ dash, words }) => (
          <button key={dash} type="button" className="ac-icon-button ac-large" aria-label={say(words)} title={say(words)} aria-pressed={same(things, 'dash') === dash} onClick={() => onLook({ dash })}>
            <i className={`stroke ${dash}`} />
          </button>
        ))}
      </div>
    </>
  )
}

function Letters({ things, onLook }: { things: readonly Thing[]; onLook: (look: Look) => void }) {
  const say = useWords()
  const names: readonly Words[] = [['Small', 'Klein'], ['Medium', 'Mittel'], ['Large', 'Groß'], ['Very large', 'Sehr groß'], ['Huge', 'Riesig']]
  const hasNote = things.some(({ kind }) => kind === 'note')
  return (
    <>
      <Swatches kind="ink" words={['Text colour', 'Textfarbe']} chosen={same(things, 'ink')} onChoose={(ink) => onLook({ ink })} />
      <div className="dots wrap">
        {hasNote ? (
          <button type="button" className="ac-button ac-quiet" aria-pressed={same(things, 'size') === 0} onClick={() => onLook({ size: 0 })}>
            {say(['Automatic', 'Automatisch'])}
          </button>
        ) : null}
        {SIZES.map((size, at) => (
          <button key={size} type="button" className="ac-button ac-quiet" aria-pressed={same(things, 'size') === size} aria-label={say(names[at] ?? names[0] ?? ['', ''])} title={say(names[at] ?? ['', ''])} onClick={() => onLook({ size })}>
            {size}
          </button>
        ))}
      </div>
      <div className="dots">
        <SignButton words={['Left', 'Links']} sign="align-left" pressed={same(things, 'align') === 'left'} onPress={() => onLook({ align: 'left' })} />
        <SignButton words={['Centre', 'Mitte']} sign="align-center" pressed={same(things, 'align') === 'center'} onPress={() => onLook({ align: 'center' })} />
        <SignButton words={['Right', 'Rechts']} sign="align-right" pressed={same(things, 'align') === 'right'} onPress={() => onLook({ align: 'right' })} />
      </div>
    </>
  )
}

function Looks({ things, onLook }: { things: readonly Thing[]; onLook: (look: Look) => void }) {
  const kinds = new Set(things.map(({ kind }) => kind))
  const only = (...allowed: Thing['kind'][]): boolean => [...kinds].every((kind) => allowed.includes(kind))
  const form = same(things, 'form')
  return (
    <>
      {only('shape') ? (
        <Opener words={['Shape', 'Form']} sign={form ?? 'shapes'}>
          <div className="dots wrap">
            {FORM_WORDS.map((one) => (
              <SignButton key={one.form} words={one.words} sign={one.form} pressed={one.form === form} onPress={() => onLook({ form: one.form })} />
            ))}
          </div>
        </Opener>
      ) : null}
      {only('note', 'shape') ? (
        <Opener words={['Fill', 'Füllung']} colour={same(things, 'fill')}>
          <Swatches kind={only('note') ? 'note' : 'fill'} words={['Fill', 'Füllung']} chosen={same(things, 'fill')} onChoose={(fill) => onLook({ fill })} />
        </Opener>
      ) : null}
      {only('shape', 'line', 'pen') ? (
        <Opener words={['Line', 'Linie']} sign="border">
          <Lines things={things} onLook={onLook} />
        </Opener>
      ) : null}
      {only('line') ? (
        <Opener words={['Way and heads', 'Verlauf und Spitzen']} sign="curved">
          <div className="dots">
            {ROUTE_WORDS.map(({ route, words, sign }) => (
              <SignButton key={route} words={words} sign={sign} pressed={same(things, 'route') === route} onPress={() => onLook({ route })} />
            ))}
          </div>
          <div className="dots">
            <SignButton words={['Head at the start', 'Spitze am Anfang']} sign="arrow-left" pressed={same(things, 'tail') === 'arrow'} onPress={() => onLook({ tail: same(things, 'tail') === 'arrow' ? 'none' : 'arrow' })} />
            <SignButton words={['Head at the end', 'Spitze am Ende']} sign="arrow-right" pressed={same(things, 'head') === 'arrow'} onPress={() => onLook({ head: same(things, 'head') === 'arrow' ? 'none' : 'arrow' })} />
          </div>
        </Opener>
      ) : null}
      {only('note', 'shape', 'text') ? (
        <Opener words={['Text', 'Text']} sign="text-box">
          <Letters things={things} onLook={onLook} />
        </Opener>
      ) : null}
    </>
  )
}

function place(session: Session, bar: RefObject<HTMLDivElement | null>): { left: number; top: number } {
  const { stage, editor } = session
  const rect = rectToScreen(editor.rectOf(editor.chosen), stage.view)
  const [wide, high] = [bar.current?.offsetWidth ?? 280, 44]
  const { voting, clock } = session.meeting.store.get()
  const free = voting || clock ? 72 : 8
  const above = rect.y - high - 62
  const below = rect.y + rect.h + 34
  const top = above > free ? above : below + high < stage.h - 8 ? below : free + 4
  return { left: Math.max(64, Math.min(stage.w - wide - 12, rect.x + rect.w / 2 - wide / 2)), top }
}

export function Chosen({ session, doing }: { session: Session; doing: Doing }) {
  const say = useWords()
  const isNarrow = useNarrow()
  const { editor, area } = session
  const bar = useRef<HTMLDivElement>(null)
  const state = useStore(editor.store, (value) => value)
  if (state.chosen.size === 0 || state.isMoving || state.editing || !state.writes) return null
  const things = editor.chosen
  const isLocked = things.every(({ locked }) => locked)
  const open = (words: Words, parts: readonly (readonly Choice[])[]) => (event: { currentTarget: HTMLButtonElement }) => void choose({ menu: area.menu, say, at: event.currentTarget, words }, parts)
  return (
    <div ref={bar} className="tray chosen" role="toolbar" aria-label={say(['Selection', 'Auswahl'])} style={isNarrow ? undefined : place(session, bar)}>
      {isLocked ? (
        <SignButton words={['Unlock', 'Entsperren']} sign="lock" pressed keys="Mod+Shift+L" onPress={() => editor.lock(false)} />
      ) : (
        <>
          <Looks things={things} onLook={(look) => editor.style(look)} />
          {things.length > 1 ? <SignButton words={['Arrange', 'Anordnen']} sign="tiles" onPress={open(['Arrange', 'Anordnen'], arranging(editor))} /> : null}
          <SignButton words={['Duplicate', 'Duplizieren']} sign="copy" keys="Mod+D" onPress={() => void editor.duplicate()} />
          <SignButton words={['Delete', 'Löschen']} sign="trash" keys="Delete" onPress={() => editor.remove()} />
        </>
      )}
      <SignButton words={['More', 'Mehr']} sign="more" onPress={open(['More', 'Mehr'], more(editor, doing))} />
    </div>
  )
}
