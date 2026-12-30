import { Facet, StateEffect } from '@codemirror/state'
import { redo, undo } from '@codemirror/commands'
import type { EditorView } from '@codemirror/view'
import type { Words } from '../core/words.ts'
import type { Facts } from '../editor/scan.ts'
import type { Macros } from './formulas.ts'

export type Kin = {
  assets: string
  facts: () => Facts[]
  macros: () => Macros
  picture: (path: string) => Promise<{ address: string } | null>
  open: (path: string) => void
  say: (words: Words) => string
  mayWrite: boolean
  tongue: string
}

export const openFront = StateEffect.define<boolean>()
export const kin = Facet.define<Kin, Kin | null>({ combine: ([first]) => first ?? null })

export function startOf(view: EditorView, dom: HTMLElement): number {
  const at = view.posAtDOM(dom)
  const line = view.state.doc.lineAt(at)
  const lead = at === line.from ? (/^\s*/.exec(line.text)?.[0].length ?? 0) : 0
  return at + lead
}

export function steppedBack(view: EditorView, event: KeyboardEvent): void {
  const key = event.key.toLowerCase()
  if (!(event.ctrlKey || event.metaKey) || (key !== 'z' && key !== 'y')) return
  event.preventDefault()
  const place = view.scrollSnapshot()
  const step = key === 'y' || event.shiftKey ? redo : undo
  if (step(view)) view.dispatch({ effects: place })
}

export function into(view: EditorView, dom: HTMLElement, offset: number): void {
  const at = Math.min(startOf(view, dom) + offset, view.state.doc.length)
  view.dispatch({ selection: { anchor: at }, scrollIntoView: true })
  view.focus()
}
