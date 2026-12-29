import { EditorState } from '@codemirror/state'
import { expect, test } from 'vitest'
import { kin, openFront, type Kin } from '../rich/around.ts'
import { pastFront, shown } from '../rich/shown.ts'

const around: Kin = { assets: '', facts: () => [], macros: () => ({}), picture: () => Promise.resolve(null), open: () => undefined, say: ([en]) => en, mayWrite: true, tongue: '' }
const SOURCE = '\\documentclass{article}\n\\title{Harbours}\n\\begin{document}\n\\section{One}\nSo $a+b$ and \\textbf{bold}.\n\\begin{itemize}\n  \\item Ships\n\\end{itemize}\n\\[ c \\]\n\\end{document}'

const begun = (doc: string, anchor = doc.length) => EditorState.create({ doc, selection: { anchor }, extensions: [kin.of(around), shown] })

function hidden(state: EditorState): string[] {
  const found: string[] = []
  state.field(shown).drawn.between(0, state.doc.length, (from, to, { spec }) => void (to > from && spec.class === undefined && found.push(state.sliceDoc(from, to))))
  return found
}

test('commands go out of sight, the source stays', () => {
  const state = begun(SOURCE)
  expect(hidden(state)).toEqual(expect.arrayContaining(['\\section{', '}', '$a+b$', '\\textbf{', '  \\item ', '\\[ c \\]']))
  expect(state.doc.toString()).toBe(SOURCE)
})

test('a formula shows its source while the cursor is in it', () => {
  const inside = begun(SOURCE, SOURCE.indexOf('a+b'))
  expect(hidden(inside)).not.toContain('$a+b$')
  expect(hidden(inside.update({ selection: { anchor: 0 } }).state)).toContain('$a+b$')
})

test('the settings of the document open and close again by themselves', () => {
  const front = SOURCE.slice(0, SOURCE.indexOf('\n\\section'))
  const state = begun(SOURCE)
  expect(hidden(state)).toContain(front)
  const open = state.update({ effects: openFront.of(true), selection: { anchor: 0 } }).state
  expect(hidden(open)).not.toContain(front)
  expect(hidden(open.update({ selection: { anchor: SOURCE.indexOf('So') } }).state)).toContain(front)
  expect(begun(SOURCE, 0).update(pastFront(begun(SOURCE, 0))).state.selection.main.head).toBe(front.length + 1)
})

test('the place of the title is not named again below its fields', () => {
  const tags = (source: string) => {
    const state = begun(source)
    let count = 0
    state.field(shown).drawn.between(source.indexOf('\\maketitle'), state.doc.length, (_from, _to, { spec }) => void (spec.widget && (count += 1)))
    return count
  }
  const body = '\\begin{document}\n\\maketitle\nWords\n\\end{document}'
  expect(tags(`\\title{Harbours}\n${body}`)).toBe(0)
  expect(tags(body)).toBe(1)
  const begins = begun(`\\title{Harbours}\n${body}`, 0)
  const { head } = begins.update(pastFront(begins)).state.selection.main
  expect(begins.sliceDoc(head, head + 5)).toBe('Words')
})

test('every state on the way of typing can be drawn', () => {
  for (let at = 0; at <= SOURCE.length; at += 1) expect(() => begun(SOURCE.slice(0, at))).not.toThrow()
})
