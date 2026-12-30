import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { inkOn } from '../draw/colour.ts'
import { MONO, SANS } from '../draw/measure.ts'
import { toScreen } from '../draw/view.ts'
import { isMono, laid, LINE, room, type Measure } from '../model/layout.ts'
import { CLEAR, freshId, LONGEST_TEXT, round, type Thing } from '../model/thing.ts'
import type { Session } from '../tools/session.ts'
import { made } from '../tools/style.ts'

const PAUSE_MS = 300
const GAP = 24

function styled(thing: Thing, text: string, measure: Measure, isDark: boolean): CSSProperties {
  const now = { ...thing, text }
  const { lines, size, width } = laid(now, measure)
  const isFree = thing.kind === 'text' && !thing.fixed
  const inner = thing.kind === 'text' ? { w: thing.w, h: thing.h } : room(thing)
  return {
    width: thing.kind === 'frame' ? thing.w : isFree ? Math.max(width, size) + size : inner.w + 2,
    height: Math.max(1, lines.length) * size * LINE + 2,
    fontSize: size,
    lineHeight: LINE,
    fontFamily: isMono(thing) ? MONO : SANS,
    textAlign: thing.align,
    whiteSpace: isFree ? 'pre' : 'pre-wrap',
    color: inkOn(thing.ink, thing.kind === 'text' ? CLEAR : thing.fill, isDark),
  }
}

function next(session: Session, thing: Thing): void {
  const { editor } = session
  const place = { x: round(thing.x + thing.w + GAP), y: thing.y }
  const there = editor.board.all().find((other) => other.kind === 'note' && Math.abs(other.x - place.x) < 20 && Math.abs(other.y - place.y) < 20)
  if (there) return editor.edit(there.id)
  const note = made('note', { ...editor.state.looks.note, fill: thing.fill }, { ...place, w: thing.w, h: thing.h, id: freshId(), by: editor.me, frame: thing.frame })
  editor.add([note])
  editor.edit(note.id)
  editor.reveal([note])
}

function Field({ session, id, measure }: { session: Session; id: string; measure: Measure }) {
  const say = useWords()
  const { editor, stage, board } = session
  const view = useStore(editor.store, (state) => state.view)
  useStore(editor.store, (state) => state.turn)
  const thing = board.get(id)
  const [text, setText] = useState(thing?.text ?? '')
  const field = useRef<HTMLTextAreaElement>(null)
  const held = useRef({ text, sent: text, isFirst: !session.editor.undoing.touches(id), timer: 0 })
  const send = (): void => {
    const { current } = held
    clearTimeout(current.timer)
    if (current.text === current.sent) return
    editor.patch([[id, { text: current.text }]], !current.isFirst)
    current.sent = current.text
    current.isFirst = false
  }
  useLayoutEffect(() => {
    field.current?.focus({ preventScroll: true })
    field.current?.select()
    const finish = (): void => {
      send()
      const last = board.get(id)
      if (last?.kind === 'text' && last.text.trim() === '') editor.remove([id])
    }
    editor.finish = finish
    return () => {
      finish()
      if (editor.finish === finish) editor.finish = () => undefined
    }
  }, [])
  if (!thing) return null
  const type = (value: string): void => {
    setText(value)
    held.current.text = value
    clearTimeout(held.current.timer)
    held.current.timer = window.setTimeout(send, PAUSE_MS)
  }
  const at = toScreen(thing, view)
  const isFrame = thing.kind === 'frame'
  const box = isFrame ? { left: at.x, top: at.y - 28, width: Math.max(120, thing.w * view.zoom) } : { left: at.x, top: at.y, width: thing.w, height: thing.h, transform: `scale(${view.zoom}) translate(50%, 50%) rotate(${thing.angle}rad) translate(-50%, -50%)`, justifyContent: thing.kind === 'text' ? 'flex-start' : 'center', alignItems: thing.kind === 'text' ? { left: 'flex-start', center: 'center', right: 'flex-end' }[thing.align] : 'center' }
  return (
    <div className={isFrame ? 'writing title' : 'writing'} style={box}>
      <textarea
        ref={field}
        className={isFrame ? 'ac-field' : undefined}
        value={text}
        rows={1}
        maxLength={isFrame ? 200 : LONGEST_TEXT}
        spellCheck={false}
        aria-label={isFrame ? say(['Name of the frame', 'Name des Rahmens']) : say(['Text', 'Text'])}
        style={isFrame ? undefined : styled(thing, text, measure, stage.dark)}
        onChange={(event) => type(isFrame ? event.target.value.replaceAll('\n', ' ') : event.target.value)}
        onKeyDown={(event) => {
          if (event.nativeEvent.isComposing) return
          const isDone = event.key === 'Escape' || (event.key === 'Enter' && (event.ctrlKey || event.metaKey || isFrame))
          if (!isDone && event.key !== 'Tab') return
          event.preventDefault()
          event.stopPropagation()
          send()
          if (event.key === 'Tab' && thing.kind === 'note') next(session, thing)
          else editor.edit(null)
        }}
      />
    </div>
  )
}

export function Writing({ session, measure }: { session: Session; measure: Measure }) {
  const editing = useStore(session.editor.store, (state) => state.editing)
  useEffect(() => {
    if (!editing) session.stage.soon()
  }, [editing, session])
  return editing ? <Field key={editing} session={session} id={editing} measure={measure} /> : null
}
