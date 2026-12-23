import { useRef, type KeyboardEvent, type RefObject } from 'react'
import { useWords } from '../core/words.ts'
import { useClipboard } from './clipboard.ts'
import type { Lens } from './lens.ts'
import { onScreen } from './lens.ts'
import type { Model } from './model.ts'
import { modsOf } from './pointer.ts'
import type { SlidesSession } from './session.ts'

type Shape = { id: number; placeholder: string | null }

const READING = new Set(['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'PageUp', 'PageDown', 'Home', 'End', 'Escape', 'Tab', 'a', 'A'])
const NATIVE = new Set(['c', 'x', 'v'])
const SMALL = new Set(['sldNum', 'dt', 'ftr', 'pic', 'chart', 'tbl', 'media'])

async function nextPlace(session: SlidesSession): Promise<void> {
  const { view } = session.store.get()
  const now = view.text?.shape ?? view.shapes[0]?.id
  const slide = await session.ask<{ shapes: readonly Shape[] }>('slide.inspect')
  const places = (slide?.shapes ?? []).filter(({ placeholder }) => placeholder && !SMALL.has(placeholder))
  const next = places[places.findIndex(({ id }) => id === now) + 1]
  if (!next) return void session.run('slide.new')
  await session.run('text.edit', { id: next.id })
  await session.run('text.selectAll')
}

export function keyFor({ session, readOnly, change }: Model) {
  return (event: KeyboardEvent): boolean => {
    const mods = modsOf(event)
    if (NATIVE.has(event.key.toLowerCase()) && mods.cmd && !mods.shift && !mods.alt) return false
    if (event.key === 'F5') return change({ presenting: { from: event.shiftKey ? session.store.get().view.slide : null, presenter: false, window: false } }), true
    if (event.key.length === 1 && !mods.cmd) return false
    if (/^(Control|Shift|Alt|Meta|AltGraph|CapsLock|Dead|F\d+|Process|Unidentified)$/.test(event.key) && event.key !== 'F2') return false
    if (event.getModifierState('AltGraph')) return false
    if (readOnly && !READING.has(event.key)) return mods.cmd
    if (event.key === 'Enter' && mods.cmd) return void nextPlace(session), true
    const { drawing } = session.store.get().view
    if (event.key === 'Escape' && drawing.tool.kind !== 'select' && !drawing.path.length) return void session.run('office.tool', { tool: { kind: 'select' } }), true
    if (event.key === 'Escape' && drawing.painter) return void session.run('format.painter', { on: false }), true
    void session.run('office.key', { key: event.key, mods })
    return true
  }
}

type Props = { model: Model; lens: Lens; field: RefObject<HTMLTextAreaElement | null> }

export function Input({ model, lens, field }: Props) {
  const say = useWords()
  const { session, readOnly, state } = model
  const composing = useRef(false)
  const { put, paste } = useClipboard(session, readOnly, false)
  const press = keyFor(model)
  const { text, shapes } = state.view
  const caret = text?.caret?.[0] ?? shapes[0]?.corners[0] ?? [0, 0]
  const [left, top] = onScreen(lens, caret)
  const draft = (written: string, as: 'draft' | 'final') => void session.run('office.type', { text: written, as })
  return (
    <textarea
      ref={field}
      className="typing"
      aria-label={say(['Slide', 'Folie'])}
      aria-multiline
      readOnly={readOnly}
      autoCapitalize="off"
      autoCorrect="off"
      spellCheck={false}
      rows={1}
      style={{ left: Math.max(0, Math.min(lens.width - 4, left)), top: Math.max(0, Math.min(lens.height - 20, top)), height: 16 }}
      onKeyDown={(event) => {
        if (composing.current || event.nativeEvent.isComposing || event.keyCode === 229) return
        if (press(event)) event.preventDefault()
      }}
      onInput={(event) => {
        if (composing.current) return
        if (event.currentTarget.value && !readOnly) session.type(event.currentTarget.value)
        event.currentTarget.value = ''
      }}
      onBeforeInput={(event) => {
        const kind = (event.nativeEvent as unknown as InputEvent).inputType
        const key = { deleteContentBackward: 'Backspace', insertParagraph: 'Enter', insertLineBreak: 'Enter' }[kind]
        if (!key || composing.current || readOnly) return
        event.preventDefault()
        void session.run('office.key', { key, mods: { shift: kind === 'insertLineBreak', alt: false, cmd: false } })
      }}
      onCompositionStart={() => (composing.current = true)}
      onCompositionUpdate={(event) => !readOnly && draft(event.data, 'draft')}
      onCompositionEnd={(event) => {
        composing.current = false
        if (!readOnly) draft(event.data, 'final')
        event.currentTarget.value = ''
      }}
      onCopy={(event) => put(event, false)}
      onCut={(event) => put(event, true)}
      onPaste={paste}
    />
  )
}
