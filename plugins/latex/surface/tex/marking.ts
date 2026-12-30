import type { Diagnostic } from '@codemirror/lint'
import type { EditorState } from '@codemirror/state'
import { said } from '../core/words.ts'
import type { Workspace } from '../core/workspace.ts'
import { checked, knownIn } from '../editor/checking.ts'
import { lineShown } from '../editor/proposal.ts'
import type { Trouble } from './log.ts'
import { plainly } from './plain.ts'
import { placeOfNear } from './places.ts'

const TEX = /\.(tex|ltx)$/i
const TELLING = /\.(tex|ltx|sty|cls|bib)$/i

export function toldBy(state: EditorState, path: string, troubles: readonly Trouble[], locale: string): Diagnostic[] {
  const { doc } = state
  return troubles.flatMap((one): Diagnostic[] => {
    const shown = lineShown(state, one.line)
    if (one.path !== path || shown < 1 || shown > doc.lines) return []
    const line = doc.line(shown)
    const near = one.near.trim().split(/\s+/).at(-1) ?? ''
    const at = placeOfNear(line.text, one.near, near)
    const from = at < 0 ? line.from + (/^\s*/.exec(line.text)?.[0].length ?? 0) : line.from + at
    const words = plainly(one)
    return [{ from, to: at < 0 ? line.to : from + near.length, severity: one.level === 'hint' ? 'info' : one.level, message: words ? said(words, locale) : one.message }]
  })
}

export function seenIn(work: Workspace, state: EditorState, path: string, told: readonly Diagnostic[]): Diagnostic[] {
  if (!TEX.test(path)) return []
  const { entries } = work.seen.get()
  const facts = work.facts()
  const known = knownIn(facts, entries.every((entry) => !TELLING.test(entry.path) || work.words(entry) !== undefined))
  const lines = new Set(told.map(({ from }) => state.doc.lineAt(from).number))
  const locale = work.surface.theme.locale
  return checked(state.doc.toString(), known)
    .filter(({ from }) => !lines.has(state.doc.lineAt(from).number))
    .map(({ from, to, words }) => ({ from, to, severity: 'warning', message: said(words, locale) }))
}
