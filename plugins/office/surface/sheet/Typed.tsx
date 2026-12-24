import { useLayoutEffect, type CSSProperties, type KeyboardEvent, type RefObject } from 'react'
import { references } from './formula.ts'
import type { Editing, Place, Written } from './editing.ts'

export const RING_COLOURS = ['#2f62c9', '#c4512d', '#2c8a4b', '#8a3fb5', '#b8860b', '#0f8f9c']
const DARK_RINGS = ['#8fb0ff', '#ff9d7a', '#7fd49b', '#d0a0ee', '#e8c15a', '#6fd3dd']

export const ringColour = (index: number, dark: boolean): string => (dark ? DARK_RINGS : RING_COLOURS)[index % RING_COLOURS.length] ?? '#2f62c9'

export function coloursOf(text: string): ReadonlyMap<string, number> {
  const known = new Map<string, number>()
  for (const { sheet, area } of references(text)) {
    const key = `${sheet ?? ''}!${area.join()}`
    if (!known.has(key)) known.set(key, known.size)
  }
  return known
}

function Mirror({ text, dark }: { text: string; dark: boolean }) {
  const colours = coloursOf(text)
  const parts = []
  let from = 0
  for (const { at, end, sheet, area } of references(text)) {
    parts.push(text.slice(from, at), <b key={at} style={{ color: ringColour(colours.get(`${sheet ?? ''}!${area.join()}`) ?? 0, dark) }}>{text.slice(at, end)}</b>)
    from = end
  }
  return (
    <div className="mirror" aria-hidden>
      {parts}
      {text.slice(from)}{'\u200b'}
    </div>
  )
}

type Props = {
  editing: Editing
  now: Written | null
  place: Place
  field: RefObject<HTMLTextAreaElement | null>
  shown: string
  label: string
  dark: boolean
  readOnly: boolean
  onKey: (event: KeyboardEvent) => void
  onFocus?: () => void
  style?: CSSProperties
  still?: boolean
}

export function Typed({ editing, now, place, field, shown, label, dark, readOnly, onKey, onFocus, style, still }: Props) {
  const text = now?.text ?? shown
  const own = now?.place === place
  useLayoutEffect(() => {
    if (!own || !now || !field.current) return
    if (document.activeElement !== field.current) field.current.focus({ preventScroll: true })
    const [start, end] = now.caret
    if (field.current.selectionStart !== start || field.current.selectionEnd !== end) field.current.setSelectionRange(start, end)
  }, [own, now?.moved, field])
  return (
    <div className="typed" style={style}>
      <Mirror text={text} dark={dark} />
      <textarea
        ref={field}
        aria-label={label}
        value={text}
        readOnly={readOnly}
        rows={1}
        inputMode={still ? 'none' : undefined}
        spellCheck={false}
        autoCapitalize="off"
        autoCorrect="off"
        onFocus={onFocus}
        onKeyDown={onKey}
        onChange={({ currentTarget: { value, selectionStart, selectionEnd } }) => {
          if (!editing.now) place === 'cell' ? editing.begin('', 'enter') : editing.begin(null, 'edit', place)
          editing.change(value, selectionStart, selectionEnd)
        }}
        onSelect={({ currentTarget: { selectionStart, selectionEnd } }) => own && editing.caret(selectionStart, selectionEnd)}
      />
    </div>
  )
}
