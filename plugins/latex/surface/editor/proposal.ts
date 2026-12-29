import { StateEffect, StateField, type EditorState, type Range } from '@codemirror/state'
import { Decoration, EditorView, WidgetType, type DecorationSet } from '@codemirror/view'
import { hunksOf, type Proposal } from '../core/hunks.ts'

const MOST_SHOWN = 400

export const setProposal = StateEffect.define<Proposal>()

export const proposal = StateField.define<Proposal | null>({
  create: () => null,
  update(before, transaction) {
    for (const effect of transaction.effects) if (effect.is(setProposal)) return effect.value
    return before && transaction.docChanged ? { base: before.base, total: before.total.compose(transaction.changes) } : before
  },
})

export const proposed = (state: EditorState | undefined): Proposal | null => state?.field(proposal, false) ?? null

class Struck extends WidgetType {
  private readonly words: string

  constructor(words: string) {
    super()
    this.words = words
  }

  override eq(other: Struck): boolean {
    return other.words === this.words
  }

  override toDOM(): HTMLElement {
    const dom = document.createElement('del')
    dom.className = 'proposed-out'
    dom.textContent = this.words.length > MOST_SHOWN ? `${this.words.slice(0, MOST_SHOWN)} …` : this.words
    return dom
  }
}

function drawn(state: EditorState): DecorationSet {
  const held = proposed(state)
  if (!held) return Decoration.none
  const ranges: Range<Decoration>[] = []
  let more = 0
  for (const { from, to, put } of hunksOf(held)) {
    const start = from + more
    if (to > from) ranges.push(Decoration.widget({ widget: new Struck(held.base.sliceString(from, to)), side: -1 }).range(start))
    if (put !== '') ranges.push(Decoration.mark({ class: 'proposed-in' }).range(start, start + put.length))
    more += put.length - (to - from)
  }
  return Decoration.set(ranges, true)
}

export const proposing = (first: Proposal | null) => [proposal.init(() => first), EditorView.decorations.compute([proposal], drawn)]

export function basedAt(state: EditorState | undefined, at: number): number {
  const total = proposed(state)?.total
  return total ? total.invertedDesc.mapPos(Math.min(at, total.newLength)) : at
}

export function facingAt(state: EditorState | undefined, at: number): number {
  const total = proposed(state)?.total
  return total ? total.mapPos(Math.min(at, total.length), 1) : at
}

export function lineShown(state: EditorState | undefined, line: number): number {
  const base = proposed(state)?.base
  if (!state || !base || line < 1 || line > base.lines) return line
  return state.doc.lineAt(facingAt(state, base.line(line).from)).number
}
