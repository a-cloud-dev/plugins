import { StateEffect, StateField, type EditorState, type Text } from '@codemirror/state'
import { Decoration, EditorView, type DecorationSet } from '@codemirror/view'
import { placeOf, type Remark } from '../core/remarks.ts'

export type Mark = { id: string; kind: 'comment' | 'change'; quote: string; from: number; to: number }
type Marks = ReadonlyMap<string, Mark>

export const setRemarks = StateEffect.define<readonly Remark[]>()
export const lookAt = StateEffect.define<string | null>()

function placed(doc: Text, remarks: readonly Remark[], before: Marks): Marks {
  const marks = new Map<string, Mark>()
  for (const one of remarks) {
    const known = before.get(one.id)
    const place = known?.quote === one.quote ? known : placeOf(doc, one)
    if (place) marks.set(one.id, { id: one.id, kind: one.kind, quote: one.quote, from: place.from, to: place.to })
  }
  return marks
}

export const marks = StateField.define<Marks>({
  create: () => new Map(),
  update(before, transaction) {
    let now = before
    if (transaction.docChanged) {
      now = new Map([...before].map(([id, mark]) => {
        const from = transaction.changes.mapPos(mark.from, mark.from === mark.to ? -1 : 1)
        return [id, { ...mark, from, to: Math.max(from, transaction.changes.mapPos(mark.to, -1)) }]
      }))
    }
    for (const effect of transaction.effects) if (effect.is(setRemarks)) now = placed(transaction.newDoc, effect.value, now)
    return now
  },
})

const looked = StateField.define<string | null>({
  create: () => null,
  update: (before, { effects }) => effects.reduce((now, effect) => (effect.is(lookAt) ? effect.value : now), before),
})

function drawn(state: EditorState): DecorationSet {
  const chosen = state.field(looked)
  const shown = [...state.field(marks).values()].filter(({ from, to }) => to > from)
  return Decoration.set(shown.map(({ id, kind, from, to }) => Decoration.mark({ class: `remark remark-${kind}${id === chosen ? ' remark-chosen' : ''}`, attributes: { 'data-remark': id } }).range(from, to)), true)
}

export const markedAt = (state: EditorState, id: string): Mark | undefined => state.field(marks, false)?.get(id)

export const marked = (onPress: (id: string) => void) => [
  marks,
  looked,
  EditorView.decorations.compute([marks, looked], drawn),
  EditorView.domEventHandlers({
    click(event) {
      const found = event.target instanceof Element ? event.target.closest('[data-remark]') : null
      const id = found?.getAttribute('data-remark')
      if (id) onPress(id)
      return false
    },
  }),
]
