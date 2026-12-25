import { type CSSProperties, type KeyboardEvent, type RefObject, useEffect, useRef } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { useClipboard } from './clipboard.ts'
import { fillFor, inkFor } from './draw/colours.ts'
import { family, PER_POINT } from './draw/fonts.ts'
import { themeOf } from './draw/objects.ts'
import type { Model } from './model.ts'
import type { Stage } from './stage.ts'
import { Suggest, type Suggestions } from './Suggest.tsx'
import { useStageMoves } from './ThingFrame.tsx'
import { Typed } from './Typed.tsx'
import type { Style } from './types.ts'

type Props = { model: Model; stage: Stage; dark: boolean; field: RefObject<HTMLTextAreaElement | null>; suggestions: Suggestions; onKey: (event: KeyboardEvent) => void; onMenu: () => void }

const COARSE = matchMedia('(pointer: coarse)').matches

function looked(style: Style, dark: boolean, zoom: number, formula: boolean): CSSProperties {
  const theme = themeOf(dark)
  const paper = style.fill ? fillFor(theme, style.fill) : theme.paper
  const side = formula ? 'left' : ({ Center: 'center', Right: 'right' } as const)[style.h as 'Center']
  return {
    fontFamily: family(style.font),
    fontSize: style.size * PER_POINT * zoom,
    fontWeight: style.bold ? 700 : 400,
    fontStyle: style.italic ? 'italic' : 'normal',
    lineHeight: 1.22,
    textAlign: side ?? 'left',
    background: paper,
    color: inkFor(theme, style.color, paper),
  }
}

function useFirstKey(field: RefObject<HTMLTextAreaElement | null>): void {
  useEffect(() => {
    const pressed = (event: globalThis.KeyboardEvent) => {
      const { activeElement } = document
      const free = activeElement === document.body || activeElement?.classList.contains('cells-scroll')
      if (!free || !field.current || document.querySelector('[role=dialog], [role=menu]')) return
      field.current.focus({ preventScroll: true })
      if (!field.current.dispatchEvent(new KeyboardEvent('keydown', event))) event.preventDefault()
    }
    document.addEventListener('keydown', pressed)
    return () => document.removeEventListener('keydown', pressed)
  }, [field])
}

export function CellInput({ model, stage, dark, field, suggestions, onKey, onMenu }: Props) {
  const say = useWords()
  const { editing, state, session, readOnly } = model
  const now = useStore(editing.store, (held) => held.now)
  const box = useRef<HTMLDivElement>(null)
  const { prepare, put, paste } = useClipboard(session, readOnly)
  useStageMoves(stage)
  useFirstKey(field)
  const here = now && now.sheet === state.view.sheet
  const at = stage.framed(here ? now.frame : state.view.cell.frame)
  const ready = at !== null
  useEffect(() => {
    if (ready && !COARSE && document.activeElement === document.body) field.current?.focus({ preventScroll: true })
  }, [ready, field])
  if (!at) return null
  const room = Math.max(at.width + 1, (box.current?.parentElement?.clientWidth ?? 0) - at.left - 4)
  const style: CSSProperties = here ? { left: at.left - 1, top: at.top - 1, minWidth: at.width + 1, minHeight: at.height + 1, maxWidth: room, ...looked(state.status.look, dark, stage.zoom, now.text.startsWith('=')) } : { left: Math.max(0, at.left), top: Math.max(0, at.top) }
  const words = `${state.view.cell.name}${state.view.cell.text ? `, ${state.view.cell.text}` : ''}`
  return (
    <div
      ref={box}
      className={here ? 'cell-input on' : 'cell-input'}
      style={style}
      onKeyDownCapture={(event) => (event.key === 'Control' || event.key === 'Meta') && void prepare()}
      onCopy={(event) => !now && put(event, false)}
      onCut={(event) => !now && put(event, true)}
      onPaste={(event) => !now && paste(event)}
      onContextMenu={(event) => {
        if (now) return
        event.preventDefault()
        onMenu()
      }}
    >
      <Typed editing={editing} now={now} place="cell" field={field} shown="" label={now ? say(['Cell being edited', 'Zelle in Bearbeitung']) : words} dark={dark} readOnly={readOnly} still={COARSE && !now} onKey={onKey} onFocus={() => editing.place('cell')} />
      {here ? <Suggest suggestions={suggestions} anchor={box} /> : null}
    </div>
  )
}
