import { autocompletion, closeBrackets, closeBracketsKeymap, completionKeymap } from '@codemirror/autocomplete'
import { defaultKeymap, history, historyKeymap, indentWithTab, toggleComment } from '@codemirror/commands'
import { bracketMatching, foldGutter, foldKeymap, foldService, HighlightStyle, indentUnit, StreamLanguage, syntaxHighlighting } from '@codemirror/language'
import { stex } from '@codemirror/legacy-modes/mode/stex'
import { lintGutter, lintKeymap } from '@codemirror/lint'
import { gotoLine, highlightSelectionMatches, search, searchKeymap } from '@codemirror/search'
import { Compartment, EditorSelection, EditorState, type Extension, type StateEffect } from '@codemirror/state'
import { drawSelection, dropCursor, EditorView, highlightActiveLine, highlightActiveLineGutter, highlightSpecialChars, keymap, lineNumbers, rectangularSelection, type Command } from '@codemirror/view'
import { tags } from '@lezer/highlight'
import { completing, completingElsewhere, type Project } from './completing.ts'
import { environments } from './pairs.ts'
import { phrases } from './phrases.ts'
import { spelling } from './spelling.ts'
import { vimKeys } from './vim.ts'
import type { Kin } from '../rich/around.ts'
import { rich } from '../rich/rich.ts'

const language = StreamLanguage.define({ ...stex, languageData: { commentTokens: { line: '%' }, closeBrackets: { brackets: ['(', '[', '{', '$'] } } })

const colours = HighlightStyle.define([
  { tag: [tags.tagName, tags.keyword], color: 'var(--tex-command)' },
  { tag: [tags.atom, tags.number], color: 'var(--tex-number)' },
  { tag: [tags.string, tags.special(tags.variableName)], color: 'var(--tex-name)' },
  { tag: tags.comment, color: 'var(--tex-comment)', fontStyle: 'italic' },
  { tag: tags.bracket, color: 'var(--tex-bracket)' },
  { tag: tags.invalid, color: 'inherit' },
])

const LEVELS = ['part', 'chapter', 'section', 'subsection', 'subsubsection', 'paragraph']
const HEADING = /^\s*\\(part|chapter|section|subsection|subsubsection|paragraph)\b/

const folds = foldService.of((state, from, to) => {
  const found = HEADING.exec(state.sliceDoc(from, to))
  if (!found) return null
  const level = LEVELS.indexOf(found[1] ?? '')
  let end = to
  for (let number = state.doc.lineAt(from).number + 1; number <= state.doc.lines; number += 1) {
    const line = state.doc.line(number)
    const next = HEADING.exec(line.text)
    if ((next && LEVELS.indexOf(next[1] ?? '') <= level) || /\\end\{document\}/.test(line.text)) break
    if (line.text.trim() !== '') end = line.to
  }
  return end > to ? { from: to, to: end } : null
})

export const wrap =
  (before: string, after = '}'): Command =>
  (view) => {
    if (view.state.readOnly) return false
    view.dispatch(
      view.state.update(
        view.state.changeByRange(({ from, to }) => ({
          changes: [{ from, insert: before }, { from: to, insert: after }],
          range: EditorSelection.range(from + before.length, to + before.length),
        })),
        { scrollIntoView: true, userEvent: 'input' },
      ),
    )
    return true
  }

const cased =
  (change: (words: string) => string): Command =>
  (view) => {
    if (view.state.readOnly) return false
    view.dispatch(view.state.changeByRange((range) => ({ changes: { from: range.from, to: range.to, insert: change(view.state.sliceDoc(range.from, range.to)) }, range })))
    return true
  }

const keys = [
  { key: 'Mod-b', run: wrap('\\textbf{') },
  { key: 'Mod-i', run: wrap('\\textit{') },
  { key: 'Mod-u', run: cased((words) => words.toUpperCase()), preventDefault: true },
  { key: 'Mod-Shift-u', run: cased((words) => words.toLowerCase()), preventDefault: true },
  { key: 'Mod-Shift-l', run: gotoLine },
  { key: 'Mod-/', run: toggleComment },
]

const look = new Compartment()
const plain = [lineNumbers(), highlightActiveLineGutter(), foldGutter(), highlightActiveLine(), lintGutter(), EditorView.contentAttributes.of({ autocapitalize: 'off', autocorrect: 'off' })]
const quiet = EditorView.contentAttributes.of({ spellcheck: 'false' })

export type Look = { kin: Kin | null; tongue: string | null }

const looks = ({ kin, tongue }: Look): Extension => (kin ? rich(kin) : [plain, tongue === null ? quiet : spelling(tongue)])

export const turned = (wanted: Look): StateEffect<unknown> => look.reconfigure(looks(wanted))

export function setup(project: Project, locale: string, mayWrite: boolean, wanted: Look): Extension {
  return [
    vimKeys,
    look.of(looks(wanted)),
    highlightSpecialChars(),
    history(),
    drawSelection(),
    dropCursor(),
    indentUnit.of('  '),
    EditorState.tabSize.of(2),
    EditorState.allowMultipleSelections.of(true),
    EditorView.lineWrapping,
    language,
    syntaxHighlighting(colours),
    bracketMatching(),
    closeBrackets(),
    environments,
    folds,
    autocompletion({ override: [completing(project), completingElsewhere(project)], icons: false, activateOnCompletion: ({ label }) => label === '\\begin' || /cite|ref|include|input/.test(label) }),
    rectangularSelection(),
    highlightSelectionMatches(),
    search({ top: true }),
    keymap.of([...keys, ...closeBracketsKeymap, ...defaultKeymap, ...searchKeymap, ...historyKeymap, ...foldKeymap, ...completionKeymap, ...lintKeymap, indentWithTab]),
    EditorState.readOnly.of(!mayWrite),
    phrases(locale),
  ]
}

export const reading = (locale: string): Extension => [lineNumbers(), EditorView.lineWrapping, language, syntaxHighlighting(colours), keymap.of(defaultKeymap), EditorState.readOnly.of(true), phrases(locale)]
