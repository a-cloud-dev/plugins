import { type CSSProperties, type KeyboardEvent, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { useWords } from '../core/words.ts'
import { shapeInk, themeOf, writtenAs } from './draw/objects.ts'
import type { Model } from './model.ts'
import type { Stage } from './stage.ts'
import { useStageMoves } from './ThingFrame.tsx'
import type { Thing } from './types.ts'

const KEPT = new Set(['Alt', 'F6', 'F1'])
const UPRIGHT = { top: 'flex-start', middle: 'center', bottom: 'flex-end' } as const

function placed(stage: Stage, thing: Thing, dark: boolean): CSSProperties | null {
  const at = stage.framed(thing.frame)
  const look = writtenAs(thing)
  if (!at || !look) return null
  const { zoom } = stage
  return {
    ...at,
    padding: `${5 * zoom}px ${7 * zoom}px`,
    alignItems: UPRIGHT[look.upright],
    transform: thing.turn ? `rotate(${thing.turn}deg)` : undefined,
    fontFamily: look.family,
    fontSize: look.size * zoom,
    fontWeight: look.weight,
    fontStyle: look.italic ? 'italic' : 'normal',
    textAlign: look.side,
    color: shapeInk(thing, themeOf(dark)),
  }
}

export function ShapeText({ model, stage, thing, typed, dark }: { model: Model; stage: Stage; thing: Thing; typed: string; dark: boolean }) {
  const say = useWords()
  const { session, change, focus } = model
  const [text, setText] = useState(`${thing.title ?? ''}${typed}`)
  const field = useRef<HTMLTextAreaElement>(null)
  const held = useRef({ text, saved: false })
  held.current.text = text
  useStageMoves(stage)
  const save = () => {
    if (held.current.saved) return
    held.current.saved = true
    if (held.current.text !== (thing.title ?? '')) void session.run('shape.setText', { id: thing.id, text: held.current.text })
  }
  const close = () => {
    save()
    change({ writing: null })
  }
  useLayoutEffect(() => {
    const box = field.current
    box?.focus({ preventScroll: true })
    box?.setSelectionRange(box.value.length, box.value.length)
  }, [])
  useLayoutEffect(() => {
    const box = field.current
    if (!box) return
    box.style.height = '0'
    box.style.height = `${box.scrollHeight}px`
  })
  const latest = useRef(save)
  latest.current = save
  useEffect(() => () => latest.current(), [])
  const press = (event: KeyboardEvent) => {
    if (event.nativeEvent.isComposing) return
    if (event.key === 'Escape') {
      event.preventDefault()
      close()
      focus()
    }
    if (!KEPT.has(event.key)) event.stopPropagation()
  }
  const at = placed(stage, thing, dark)
  return (
    <div className="shape-text" style={at ?? { visibility: 'hidden' }}>
      <textarea ref={field} rows={1} value={text} spellCheck aria-label={say(['Text in the shape', 'Text in der Form'])} onChange={(event) => setText(event.currentTarget.value)} onKeyDown={press} onBlur={close} />
    </div>
  )
}
